use crate::{
    adb::{self, Device, Phone},
    agent,
    diagnostics::{self as diag, Code, Step},
    net::{self, Adapter, Public},
    route::{Guard, Mode},
    store::{self, History, Record, Settings, Stats},
    Result,
};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{channel, Receiver, RecvTimeoutError, Sender},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Default)]
pub struct View {
    pub devices: Vec<Device>,
    pub id: String,
    pub adb_found: bool,
    pub agent: bool,
    pub paired: bool,
    pub phone: Option<Phone>,
    pub card: Option<Adapter>,
    pub ip: Public,
    pub note: String,
    pub error: bool,
    pub busy: String,
    pub rotating: bool,
    pub records: Vec<Record>,
    pub stats: Stats,
    pub mode: Mode,
    pub logs: Vec<String>,
    pub report: Option<PathBuf>,
    pub report_error: bool,
    pub next: Option<Instant>,
    pub runs: u32,
    pub failures: u32,
    pub cfg: Settings,
}
impl View {
    fn history_id(&self) -> String {
        if self.paired {
            self.id.to_ascii_lowercase()
        } else {
            self.id.clone()
        }
    }
    fn finished_run(&mut self) -> bool {
        self.runs += 1;
        self.failures = if self.error { self.failures + 1 } else { 0 };
        self.runs >= self.cfg.limit || self.failures >= 3
    }
    pub fn ready(&self) -> bool {
        self.phone.as_ref().is_some_and(Phone::ready) && self.card.is_some()
    }
    pub fn reason(&self) -> &'static str {
        if self.agent && self.phone.is_none() {
            return "Chờ Agent. Mở Thiết bị để kiểm tra USB hoặc dùng ADB dự phòng.";
        }
        if !self.adb_found && !self.agent {
            return "Không thấy ADB. Đặt platform-tools cạnh SimLink.exe.";
        }
        if self.paired && !self.agent && self.devices.is_empty() {
            return "Chưa thấy OPPO đã ghép. Kiểm tra cáp và bật gỡ lỗi USB.";
        }
        if self.id.is_empty() {
            return "Chọn điện thoại có SIM ở mục Thiết bị.";
        }
        if let Some(p) = &self.phone {
            if p.airplane {
                return "Điện thoại đang bật chế độ máy bay.";
            }
            if !p.tether {
                return "Cần bật chia sẻ mạng USB trên điện thoại.";
            }
            if self.card.is_none() {
                return "Đang chờ Windows nhận card mạng USB và cấp IPv4.";
            }
            if p.source.starts_with("wlan") {
                return "Máy đang chia sẻ Wi-Fi. Chuyển sang SIM để đo IP 4G.";
            }
            if !p.data {
                return "Dữ liệu di động đang tắt.";
            }
            if !p.cell() {
                return "Chưa xác minh được đường truyền di động trên Android.";
            }
            return "Đường truyền di động đã sẵn sàng.";
        }
        match self
            .devices
            .iter()
            .find(|d| d.serial == self.id)
            .map(|d| d.state.as_str())
        {
            Some("unauthorized") => "Mở khóa điện thoại và cho phép gỡ lỗi USB.",
            Some("offline") => "ADB đang ngoại tuyến. Hãy cắm lại cáp.",
            Some(_) => "Đang đọc trạng thái điện thoại.",
            _ => "Chưa kết nối điện thoại đã chọn. Kiểm tra cáp USB.",
        }
    }
}
#[derive(Clone, Debug)]
pub enum Action {
    Refresh,
    Select(String),
    UseAgent(bool),
    Check,
    Rotate,
    Cell,
    Usb,
    Save(Settings),
    Mode(Mode),
    Auto(bool),
    Clear,
    Export,
    Report,
    Exit,
}
pub struct Client {
    pub send: Sender<Action>,
    pub recv: Receiver<View>,
    pub cancel: Arc<AtomicBool>,
    pub join: Option<thread::JoinHandle<()>>,
}
impl Client {
    pub fn start(base: PathBuf, dir: PathBuf) -> Self {
        let (tx, rx) = channel();
        let (s, r) = channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = cancel.clone();
        let join = thread::spawn(move || {
            let paired = agent::mode(&base);
            let mut v = View {
                cfg: Settings::load(&dir),
                agent: paired,
                paired,
                ..Default::default()
            };
            v.id = v.cfg.serial.clone();
            let logs = std::fs::read_to_string(dir.join("simlink.log")).unwrap_or_default();
            v.logs = logs.lines().rev().take(120).map(String::from).collect();
            diag::event(&dir, &v, Step::Start, Code::Begin, Duration::ZERO, 0);
            let db = match History::open(&dir) {
                Ok(h) => h,
                Err(e) => {
                    v.note = format!("Không mở được SQLite. {e}");
                    v.error = true;
                    diag::system(&dir, Step::Database, Code::Storage);
                    let _ = s.send(v.clone());
                    while let Ok(action) = rx.recv() {
                        if matches!(action, Action::Exit) {
                            break;
                        }
                        if matches!(action, Action::Report) {
                            v.report = diag::export(&base, &dir).ok();
                            v.report_error = v.report.is_none();
                        }
                        let _ = s.send(v.clone());
                    }
                    return;
                }
            };
            let mut e = Engine {
                tx: s,
                v,
                dir,
                base,
                db,
                adb: PathBuf::new(),
                guard: Guard::default(),
                cancel: stop,
                usb_attempt: false,
                cell_attempt: false,
                last_check: None,
            };
            let mut monitor = diag::Monitor::default();
            e.history();
            e.handle(Action::Refresh);
            loop {
                let wait =
                    e.v.next
                        .map(|n| n.saturating_duration_since(Instant::now()))
                        .unwrap_or(Duration::from_secs(6))
                        .min(Duration::from_secs(6));
                match rx.recv_timeout(wait) {
                    Ok(Action::Exit) | Err(RecvTimeoutError::Disconnected) => {
                        diag::system(&e.dir, Step::Exit, Code::Ok);
                        break;
                    }
                    Ok(act) => e.handle(act),
                    Err(RecvTimeoutError::Timeout) => {
                        if e.v.next.is_some_and(|n| n <= Instant::now()) {
                            e.handle(Action::Rotate);
                            if e.v.finished_run() {
                                e.v.next = None;
                                e.note(
                                    "Đã dừng lịch do đạt giới hạn hoặc lỗi 3 lần liên tiếp.",
                                    e.v.error,
                                );
                            } else {
                                e.schedule()
                            }
                            e.publish()
                        } else {
                            let timer = Instant::now();
                            let result = e.poll();
                            monitor.poll(
                                &e.dir,
                                &e.v,
                                result.as_ref().err().map(String::as_str),
                                timer.elapsed(),
                            );
                            if let Err(msg) = result {
                                if e.v.note != msg {
                                    e.note(&msg, true)
                                }
                            }
                            e.publish()
                        }
                    }
                }
            }
        });
        Self {
            send: tx,
            recv: r,
            cancel,
            join: Some(join),
        }
    }
}
impl Drop for Client {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::SeqCst);
        let _ = self.send.send(Action::Exit);
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}
struct Engine {
    tx: Sender<View>,
    v: View,
    dir: PathBuf,
    base: PathBuf,
    db: History,
    adb: PathBuf,
    guard: Guard,
    cancel: Arc<AtomicBool>,
    usb_attempt: bool,
    cell_attempt: bool,
    last_check: Option<Instant>,
}
fn choose(devices: &[Device], cards: &[Adapter], saved: &str) -> String {
    if !saved.is_empty() {
        return saved.to_owned();
    }
    let matching: Vec<_> = devices
        .iter()
        .filter(|d| {
            d.state == "device"
                && cards
                    .iter()
                    .any(|c| c.serial.eq_ignore_ascii_case(&d.serial))
        })
        .collect();
    if matching.len() == 1 {
        matching[0].serial.clone()
    } else {
        String::new()
    }
}
fn paired_device(devices: Vec<Device>, pin: &[u8; 32], saved: &str) -> Result<Vec<Device>> {
    let matches: Vec<_> = devices
        .into_iter()
        .filter(|d| {
            agent::usb_matches(pin, &d.serial)
                && (saved.is_empty() || saved.eq_ignore_ascii_case(&d.serial))
        })
        .collect();
    if matches.len() > 1 {
        return Err("Trùng mã USB. Chỉ kết nối một OPPO đã ghép.".into());
    }
    Ok(matches)
}
fn verdict(before: &str, after: &str, seen: bool) -> &'static str {
    if before == after {
        "Trùng IP"
    } else if seen {
        "Đã dùng"
    } else {
        "Đã đổi"
    }
}
impl Engine {
    fn publish(&self) {
        let _ = self.tx.send(self.v.clone());
    }
    fn busy(&mut self, text: &str) {
        self.v.busy = text.into();
        self.publish();
    }
    fn note(&mut self, text: &str, error: bool) {
        self.v.note = text.into();
        self.v.error = error;
        store::log(&self.dir, text);
        self.v.logs.insert(0, format!("{}  {text}", store::now()));
        self.v.logs.truncate(150);
    }
    fn history(&mut self) {
        let id = self.v.history_id();
        self.v.stats = self.db.stats(&id);
        self.v.records = self.db.recent(&id, 500).unwrap_or_default();
    }
    fn schedule(&mut self) {
        self.v.next = Some(Instant::now() + Duration::from_secs(60 * self.v.cfg.minutes as u64))
    }
    fn clear_ip(&mut self) {
        self.v.ip = Public::default();
        self.last_check = None;
    }
    fn refresh(&mut self) -> Result<()> {
        let prev = self.v.card.as_ref().map(|a| a.luid);
        let previous_source = self.v.phone.as_ref().map(|p| p.source.clone());
        self.v.phone = None;
        self.v.card = None;
        if self.v.agent {
            self.v.devices.clear();
            let (card, phone) = agent::discover(&self.base, &self.v.id)?;
            if self.v.id.is_empty() {
                self.v.id = card.serial.to_ascii_lowercase();
                self.v.cfg.serial = self.v.id.clone();
                self.v.cfg.save(&self.dir)?;
                self.history();
            }
            self.v.devices.push(Device {
                serial: self.v.id.clone(),
                model: phone.model.clone(),
                state: "agent".to_owned(),
            });
            if prev != Some(card.luid)
                || previous_source.as_ref() != Some(&phone.source)
                || !phone.ready()
            {
                self.clear_ip();
            }
            self.v.phone = Some(phone);
            self.v.card = Some(card);
            return Ok(());
        }
        let adb = if self.v.paired {
            let path = self.base.join("platform-tools/adb.exe");
            path.is_file().then_some(path)
        } else {
            adb::find(&self.base)
        };
        let Some(adb) = adb else {
            self.v.adb_found = false;
            self.v.devices.clear();
            self.clear_ip();
            return Err(self.v.reason().into());
        };
        self.adb = adb;
        self.v.adb_found = true;
        self.v.devices.clear();
        let cards = net::adapters();
        let id = if self.v.paired {
            let pin = agent::usb_pin(&self.base)?;
            self.v.devices = paired_device(adb::list(&self.adb)?, &pin, &self.v.id)?;
            self.v
                .devices
                .first()
                .map(|d| d.serial.clone())
                .unwrap_or_else(|| self.v.id.clone())
        } else {
            self.v.devices = adb::list(&self.adb)?;
            choose(&self.v.devices, &cards, &self.v.id)
        };
        if id != self.v.id {
            self.v.id = id.clone();
            self.v.cfg.serial = id.clone();
            self.v.cfg.save(&self.dir)?;
            self.history()
        }
        if !self
            .v
            .devices
            .iter()
            .any(|d| d.serial == id && d.state == "device")
        {
            self.clear_ip();
            self.usb_attempt = false;
            self.cell_attempt = false;
            return Ok(());
        }
        self.v.card = cards.into_iter().find(|a| {
            a.serial.eq_ignore_ascii_case(&id) && !a.local.is_empty() && !a.gw.is_empty()
        });
        let p = adb::status(&self.adb, &id)?;
        if let Some(c) = &self.v.card {
            if !p.gateway.is_empty() && c.gw != p.gateway {
                self.clear_ip();
                return Err("Gateway USB khác với điện thoại đã chọn.".into());
            }
        }
        if prev != self.v.card.as_ref().map(|a| a.luid)
            || previous_source.as_ref() != Some(&p.source)
            || !p.ready()
        {
            self.clear_ip()
        }
        self.v.phone = Some(p);
        Ok(())
    }
    fn poll(&mut self) -> Result<()> {
        if let Err(e) = self.refresh() {
            self.clear_ip();
            return Err(e);
        }
        if let Some(p) = &self.v.phone {
            if !self.v.agent
                && !p.tether
                && !p.airplane
                && p.data
                && self.v.cfg.auto_usb
                && !self.usb_attempt
            {
                self.usb_attempt = true;
                diag::event(
                    &self.dir,
                    &self.v,
                    Step::AutoUsb,
                    Code::Begin,
                    Duration::ZERO,
                    0,
                );
                self.usb()?;
                self.note("Đã yêu cầu chia sẻ mạng qua USB.", false);
                return Ok(());
            }
            if p.tether {
                self.usb_attempt = false;
            }
            if self.v.cfg.auto_cell && !self.cell_attempt && !p.airplane && (p.wifi || !p.data) {
                self.cell_attempt = true;
                diag::event(
                    &self.dir,
                    &self.v,
                    Step::AutoCell,
                    Code::Begin,
                    Duration::ZERO,
                    0,
                );
                self.cell()?;
                self.note("Đã yêu cầu chuyển sang SIM.", false);
                return Ok(());
            }
        }
        if self.v.ready() && self.last_check.is_none_or(|t| t.elapsed().as_secs() >= 180) {
            self.last_check = Some(Instant::now());
            let info = match self.measure("") {
                Ok(info) => info,
                Err(e) => {
                    self.v.ip = Public::default();
                    return Err(e);
                }
            };
            if !self.db.seen(&self.v.history_id(), &info.ip) {
                self.record(Record {
                    time: store::now(),
                    after: info.ip.clone(),
                    method: "Kiểm tra".into(),
                    result: "Đã đo".into(),
                    detail: info.host.clone(),
                    ..Default::default()
                })?;
            }
            self.v.ip = info;
            self.last_check = Some(Instant::now());
            if self.v.note.is_empty() || self.v.error {
                self.note("Đã xác minh IPv4 qua USB di động.", false)
            }
        }
        Ok(())
    }
    fn require(&self) -> Result<&Adapter> {
        if !self.v.ready() {
            return Err(self.v.reason().into());
        }
        self.v.card.as_ref().ok_or_else(|| self.v.reason().into())
    }
    fn measure(&mut self, host: &str) -> Result<Public> {
        let card = self.require()?.clone();
        let info = net::check(&card, host, |service, problem, elapsed| {
            let step = match service {
                "ipinfo.io" => Step::IpInfo,
                "api.ipify.org" => Step::Ipify,
                "api6.ipify.org" => Step::IpifyV6,
                "checkip.amazonaws.com" => Step::AmazonCheckIp,
                _ => Step::CheckIp,
            };
            diag::event(
                &self.dir,
                &self.v,
                step,
                problem.map_or(Code::Ok, Code::error),
                elapsed,
                0,
            );
        })?;
        let after = if self.v.agent {
            agent::status(&self.base, &card)?
        } else {
            adb::status(&self.adb, &self.v.id)?
        };
        if !after.ready()
            || self
                .v
                .phone
                .as_ref()
                .is_none_or(|p| p.source != after.source)
            || net::for_phone(&self.v.id)
                .is_none_or(|c| c.luid != card.luid || c.local != card.local)
        {
            self.clear_ip();
            return Err("Nguồn mạng đã thay đổi trong khi đo. Hãy kiểm tra lại.".into());
        }
        Ok(info)
    }
    fn agent_action(&self, op: &str) -> Result<()> {
        let card = self
            .v
            .card
            .as_ref()
            .ok_or("Không tìm thấy card mạng USB.")?;
        if agent::request(&self.base, card, op)? != "OK" {
            return Err("Agent không xác nhận thao tác.".into());
        }
        Ok(())
    }
    fn cell(&self) -> Result<()> {
        if self.v.agent {
            return self.agent_action("CELL");
        }
        if self.v.phone.is_none() {
            return Err(self.v.reason().into());
        }
        adb::shell(
            &self.adb,
            &self.v.id,
            "cmd connectivity airplane-mode disable; svc data enable; svc wifi disable",
        )?;
        Ok(())
    }
    fn usb(&self) -> Result<()> {
        if self.v.agent {
            return Err("Chọn Khôi phục chia sẻ USB ngay trên điện thoại.".into());
        }
        if self.v.phone.is_none() {
            return Err(self.v.reason().into());
        }
        adb::shell(&self.adb, &self.v.id, "svc usb setFunctions rndis")?;
        Ok(())
    }
    fn record(&mut self, r: Record) -> Result<()> {
        self.db.add(&self.v.history_id(), &r)?;
        self.history();
        Ok(())
    }
    fn restore(&mut self, air: bool) -> Result<()> {
        let start = Instant::now();
        let mut retried = false;
        while start.elapsed().as_secs() < 50 {
            thread::sleep(Duration::from_millis(1300));
            if self.refresh().is_err() {
                continue;
            }
            if self.v.ready() {
                return Ok(());
            }
            if !self.v.agent && !retried && start.elapsed().as_secs() >= 7 {
                if let Some(p) = &self.v.phone {
                    retried = true;
                    if air && p.airplane {
                        let _ = adb::shell(
                            &self.adb,
                            &self.v.id,
                            "cmd connectivity airplane-mode disable",
                        );
                    }
                    if !p.data {
                        let _ = adb::shell(&self.adb, &self.v.id, "svc data enable");
                    }
                    if !p.tether {
                        let _ = self.usb();
                    }
                }
            }
        }
        Err(format!("Chưa khôi phục sau 50 giây. {}", self.v.reason()))
    }
    fn rotate(&mut self) -> Result<String> {
        self.refresh()?;
        self.require()?;
        self.busy("Đang xác minh IP trước khi đổi…");
        let mut current = self.measure("")?;
        self.v.ip = current.clone();
        let cfg = self.v.cfg.clone();
        let original = current.ip.clone();
        for i in 1..=cfg.tries {
            if self.cancel.load(Ordering::SeqCst) {
                return Ok("Đã dừng trước khi ngắt kết nối.".into());
            }
            if i > 1 {
                self.refresh()?;
                self.require()?;
            }
            if !self.v.agent && cfg.air && adb::in_call(&self.adb, &self.v.id)? {
                return Err("Đã bỏ qua lần đổi này vì SIM đang có cuộc gọi.".into());
            }
            let started = Instant::now();
            let method = if cfg.air { "Máy bay" } else { "Dữ liệu" };
            self.busy(&format!(
                "Lần {i}/{}  •  Đang kết nối lại mạng di động…",
                cfg.tries
            ));
            self.clear_ip();
            diag::event(
                &self.dir,
                &self.v,
                Step::Cycle,
                Code::Begin,
                Duration::ZERO,
                i,
            );
            let cycle = if self.v.agent {
                self.agent_action(&format!(
                    "{}-{}",
                    if cfg.air { "AIR" } else { "DATA" },
                    cfg.pause
                ))
            } else {
                adb::cycle(&self.adb, &self.v.id, cfg.air, cfg.pause)
            };
            self.busy("Đang chờ đường truyền 4G phục hồi…");
            diag::event(
                &self.dir,
                &self.v,
                Step::Cycle,
                cycle.as_ref().err().map_or(Code::Ok, |e| Code::error(e)),
                started.elapsed(),
                i,
            );
            let wait = Instant::now();
            let restored = self.restore(cfg.air);
            diag::event(
                &self.dir,
                &self.v,
                Step::Restore,
                restored.as_ref().err().map_or(Code::Ok, |e| Code::error(e)),
                wait.elapsed(),
                i,
            );
            let outcome = restored.and(cycle).and_then(|_| {
                self.busy("Đang so sánh IPv4 công khai…");
                self.measure(&current.host)
            });
            let mut record = Record {
                time: store::now(),
                before: current.ip.clone(),
                method: method.into(),
                seconds: started.elapsed().as_secs(),
                ..Default::default()
            };
            let new = match outcome {
                Err(e) => {
                    record.result = "Lỗi".into();
                    record.detail = e.clone();
                    self.record(record)?;
                    return Err(e);
                }
                Ok(v) => v,
            };
            let seen = self.db.seen(&self.v.history_id(), &new.ip) || new.ip == original;
            let label = verdict(&current.ip, &new.ip, seen);
            let result = if current.ip == new.ip {
                Code::Same
            } else if seen {
                Code::Seen
            } else {
                Code::Changed
            };
            diag::event(
                &self.dir,
                &self.v,
                Step::Compare,
                result,
                started.elapsed(),
                i,
            );
            record.after = new.ip.clone();
            record.result = label.into();
            record.detail = new.host.clone();
            self.record(record)?;
            self.v.ip = new.clone();
            self.last_check = Some(Instant::now());
            let done = label == "Đã đổi" || (label == "Đã dùng" && !cfg.skip_seen);
            if done {
                return Ok(format!(
                    "{label}  •  {} → {}  •  {} giây",
                    current.ip,
                    new.ip,
                    started.elapsed().as_secs()
                ));
            }
            current = new;
            if self.cancel.load(Ordering::SeqCst) {
                return Ok("Đã khôi phục mạng và dừng thử lại.".into());
            }
            if i < cfg.tries {
                self.busy("IP chưa đạt yêu cầu. Đợi 3 giây trước khi thử lại…");
                thread::sleep(Duration::from_secs(3));
            }
        }
        Err(format!(
            "Mạng đã phục hồi. Sau {} lần, chưa có IP mới phù hợp.",
            cfg.tries
        ))
    }
    fn execute(&mut self, action: Action) -> Result<String> {
        match action {
            Action::Refresh => {
                self.poll()?;
                Ok(String::new())
            }
            Action::UseAgent(agent) => {
                if !self.v.paired {
                    return Err("Chỉ có thể chuyển kết nối trong gói PC đã ghép.".into());
                }
                if self.guard.mode != Mode::Default {
                    return Err("Đưa mạng về Mặc định trước khi chuyển kết nối.".into());
                }
                if !agent {
                    agent::usb_pin(&self.base)?;
                    if !self.base.join("platform-tools/adb.exe").is_file() {
                        return Err("Thiếu ADB dự phòng. Giải nén toàn bộ gói PC mới.".into());
                    }
                }
                self.v.next = None;
                self.v.agent = agent;
                self.v.adb_found = false;
                self.adb.clear();
                self.v.devices.clear();
                self.v.phone = None;
                self.v.card = None;
                self.usb_attempt = false;
                self.cell_attempt = false;
                self.clear_ip();
                self.v.error = false;
                self.v.note.clear();
                self.poll()?;
                Ok(if self.v.ready() {
                    if agent {
                        "Đã kết nối lại bằng Agent."
                    } else {
                        "Đang dùng ADB dự phòng cho phiên này."
                    }
                } else {
                    self.v.reason()
                }
                .into())
            }
            Action::Select(id) => {
                if self.v.paired {
                    return Err("Gói PC riêng chỉ dùng với OPPO đã ghép.".into());
                }
                if self.guard.mode != Mode::Default {
                    return Err("Đưa mạng về Mặc định trước khi đổi điện thoại.".into());
                }
                if !self.v.devices.iter().any(|d| d.serial == id) {
                    return Err("Thiết bị đã rút cáp.".into());
                }
                self.v.next = None;
                self.clear_ip();
                self.v.cfg.serial = id.clone();
                self.v.id = id;
                self.v.cfg.auto_usb = false;
                self.v.cfg.auto_cell = false;
                self.v.cfg.save(&self.dir)?;
                self.usb_attempt = false;
                self.cell_attempt = false;
                self.history();
                self.poll()?;
                Ok("Đã ghi nhớ điện thoại này.".into())
            }
            Action::Check => {
                let t = Instant::now();
                self.clear_ip();
                self.refresh()?;
                let ip = self.measure("")?;
                self.v.ip = ip.clone();
                self.last_check = Some(Instant::now());
                self.record(Record {
                    time: store::now(),
                    after: ip.ip,
                    method: "Kiểm tra".into(),
                    result: "Đã đo".into(),
                    seconds: t.elapsed().as_secs(),
                    detail: ip.host.clone(),
                    ..Default::default()
                })?;
                Ok(format!("Đã đo IP qua USB bằng {}.", ip.host))
            }
            Action::Rotate => self.rotate(),
            Action::Cell | Action::Usb => {
                self.refresh()?;
                let usb = matches!(action, Action::Usb);
                if usb {
                    self.usb()?
                } else {
                    self.cell()?
                }
                self.clear_ip();
                thread::sleep(Duration::from_secs(3));
                let _ = self.poll();
                if usb && self.v.phone.as_ref().is_none_or(|p| !p.tether) {
                    return Err("Mở cài đặt Android và bật Chia sẻ kết nối USB.".into());
                }
                Ok("Đã gửi lệnh. Kiểm tra trạng thái đường truyền trên màn hình.".into())
            }
            Action::Save(mut cfg) => {
                if self.v.next.is_some() && cfg != self.v.cfg {
                    self.v.next = None;
                    self.note("Đã dừng lịch do thay đổi thiết lập.", false);
                }
                cfg.serial = self.v.id.clone();
                cfg.save(&self.dir)?;
                self.v.cfg = cfg;
                self.cell_attempt = false;
                self.usb_attempt = false;
                if self.v.next.is_some() {
                    self.schedule()
                }
                Ok("Đã lưu thiết lập.".into())
            }
            Action::Auto(on) => {
                if on {
                    self.refresh()?;
                    self.require()?;
                    self.v.runs = 0;
                    self.v.failures = 0;
                    self.schedule();
                    Ok("Đã bật lịch đổi IP.".into())
                } else {
                    self.v.next = None;
                    Ok("Đã dừng lịch đổi IP.".into())
                }
            }
            Action::Mode(mode) => {
                if mode == Mode::Default {
                    self.guard.reset()?
                } else {
                    self.refresh()?;
                    let card = self.require()?.clone();
                    self.guard.apply(mode, &card)?;
                }
                self.v.card = net::for_phone(&self.v.id);
                Ok(format!("Chế độ mạng  •  {}", mode.name()))
            }
            Action::Clear => {
                self.db.clear(&self.v.history_id())?;
                self.history();
                Ok("Đã xóa lịch sử IP của máy đã chọn.".into())
            }
            Action::Export => {
                let path = self.db.export(&self.v.history_id(), &self.dir)?;
                Ok(format!("Đã xuất {}", path.display()))
            }
            Action::Report => {
                self.v.report_error = false;
                self.v.report = None;
                match diag::export(&self.base, &self.dir) {
                    Ok(path) => {
                        self.v.report = Some(path);
                        Ok(String::new())
                    }
                    Err(e) => {
                        self.v.report_error = true;
                        Err(e)
                    }
                }
            }
            Action::Exit => Ok(String::new()),
        }
    }
    fn handle(&mut self, act: Action) {
        let step = Step::from(&act);
        let started = Instant::now();
        if step != Step::ExportLog {
            diag::event(&self.dir, &self.v, step, Code::Begin, Duration::ZERO, 0);
        }
        self.v.rotating = matches!(act, Action::Rotate);
        self.busy(if matches!(act, Action::Check) {
            "Đang kiểm tra IPv4 qua USB…"
        } else {
            "Đang cập nhật…"
        });
        let result = self.execute(act);
        self.v.mode = self.guard.mode;
        let code = diag::completed(&self.v, &result, step);
        diag::event(&self.dir, &self.v, step, code, started.elapsed(), 0);
        match result {
            Ok(s) => {
                if !s.is_empty() {
                    self.note(&s, false)
                }
            }
            Err(e) => {
                if !self.v.ready() {
                    self.clear_ip()
                }
                self.note(&e, true)
            }
        }
        self.v.rotating = false;
        self.cancel.store(false, Ordering::SeqCst);
        self.v.mode = self.guard.mode;
        self.v.busy.clear();
        self.publish()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_switch_to_other_phone() {
        let d = |id: &str| Device {
            serial: id.into(),
            state: "device".into(),
            ..Default::default()
        };
        let c = |id: &str| Adapter {
            serial: id.into(),
            ..Default::default()
        };
        assert_eq!(choose(&[d("j7"), d("op")], &[c("OP")], ""), "op");
        assert_eq!(choose(&[d("j7")], &[c("j7")], "op"), "op");
        assert_eq!(choose(&[d("j7"), d("op")], &[c("op"), c("j7")], ""), "");
        assert_eq!(choose(&[d("j7")], &[], ""), "");
    }
    #[test]
    fn paired_adb_filters_other_phones_and_keeps_original_case() {
        use sha2::{Digest, Sha256};
        let pin: [u8; 32] = Sha256::digest(b"op-test").into();
        let d = |id: &str| Device {
            serial: id.into(),
            ..Default::default()
        };
        let pick = paired_device(vec![d("other"), d("Op-Test")], &pin, "").unwrap();
        assert_eq!(pick.len(), 1);
        assert_eq!(pick[0].serial, "Op-Test");
        assert!(paired_device(vec![d("other")], &pin, "op-test")
            .unwrap()
            .is_empty());
        assert!(paired_device(vec![d("op-test")], &pin, "other")
            .unwrap()
            .is_empty());
        assert!(paired_device(vec![d("op-test"), d("OP-TEST")], &pin, "").is_err());
        let view = View {
            paired: true,
            id: "Op-Test".into(),
            ..Default::default()
        };
        assert_eq!(view.history_id(), "op-test");
    }
    #[test]
    fn scheduler_stops_at_limit_or_errors() {
        let mut v = View::default();
        v.cfg.limit = 2;
        assert!(!v.finished_run());
        assert!(v.finished_run());
        let mut v = View::default();
        v.cfg.limit = 20;
        v.error = true;
        assert!(!v.finished_run());
        assert!(!v.finished_run());
        v.error = false;
        assert!(!v.finished_run());
        assert_eq!(v.failures, 0);
        v.error = true;
        assert!(!v.finished_run());
        assert!(!v.finished_run());
        assert!(v.finished_run());
    }
    #[test]
    fn compare() {
        assert_eq!(verdict("a", "a", true), "Trùng IP");
        assert_eq!(verdict("a", "b", true), "Đã dùng");
        assert_eq!(verdict("a", "b", false), "Đã đổi")
    }
}
