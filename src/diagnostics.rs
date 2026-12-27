//! Support reports are rendered only from typed values. Never append raw logs, paths,
//! device identifiers, network addresses, commands, or error messages to this stream.
use crate::{
    engine::{Action, View},
    net,
    route::Mode,
    Result,
};
use chrono::{Local, TimeZone};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

const CURRENT: &str = "diagnostics.jsonl";
const PREVIOUS: &str = "diagnostics.previous.jsonl";
const LIMIT: u64 = 512 * 1024;
const KEEP: usize = 300;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Step {
    Start,
    Exit,
    Crash,
    Startup,
    Database,
    Poll,
    Refresh,
    Select,
    UseAgent,
    UseAdb,
    CheckIp,
    IpInfo,
    Ipify,
    AmazonCheckIp,
    IpifyV6,
    Rotate,
    Cycle,
    Restore,
    Compare,
    MobileData,
    Usb,
    Save,
    Route,
    ScheduleOn,
    ScheduleOff,
    ClearHistory,
    ExportCsv,
    ExportLog,
    AutoUsb,
    AutoCell,
}
impl From<&Action> for Step {
    fn from(action: &Action) -> Self {
        match action {
            Action::Refresh => Self::Refresh,
            Action::Select(_) => Self::Select,
            Action::UseAgent(true) => Self::UseAgent,
            Action::UseAgent(false) => Self::UseAdb,
            Action::Check => Self::CheckIp,
            Action::Rotate => Self::Rotate,
            Action::Cell => Self::MobileData,
            Action::Usb => Self::Usb,
            Action::Save(_) => Self::Save,
            Action::Mode(_) => Self::Route,
            Action::Auto(true) => Self::ScheduleOn,
            Action::Auto(false) => Self::ScheduleOff,
            Action::Clear => Self::ClearHistory,
            Action::Export => Self::ExportCsv,
            Action::Report => Self::ExportLog,
            Action::Exit => Self::Exit,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Code {
    Begin,
    Ok,
    Waiting,
    Failure,
    OsError(u16),
    HttpStatus(u16),
    Panic,
    MissingKey,
    InvalidKey,
    AgentConnect,
    AgentReply,
    AgentAuth,
    AgentProtocol,
    AgentBusy,
    AgentRejected,
    Pairing,
    AdbMissing,
    Unauthorized,
    Offline,
    AdbServer,
    AdbDevice,
    PhoneStatus,
    Call,
    NetworkState,
    NoUsb,
    AdapterBind,
    GatewayMismatch,
    SourceChanged,
    Timeout,
    Permission,
    Dns,
    Tls,
    Http,
    CheckIp,
    RestoreTimeout,
    NoNewIp,
    Changed,
    Same,
    Seen,
    Storage,
    Graphics,
    AlreadyRunning,
}
impl Code {
    pub fn error(s: &str) -> Self {
        let msg = s.to_lowercase();
        let has = |part: &str| msg.contains(part);
        if let Some(n) = msg
            .split_once("(os error ")
            .and_then(|(_, r)| r.split_once(')'))
            .and_then(|(value, _)| value.parse::<u16>().ok())
        {
            return Self::OsError(n);
        }
        if let Some(status) = msg
            .split_once("http/")
            .and_then(|(_, r)| r.split_whitespace().nth(1))
            .and_then(|s| s.parse::<u16>().ok())
            .filter(|s| (100..=599).contains(s))
        {
            return Self::HttpStatus(status);
        }
        if has("thiếu agent.key") {
            Self::MissingKey
        } else if has("khóa agent") || has("ghép lại simlink") {
            Self::InvalidKey
        } else if has("mã nhận diện") || has("trùng mã usb") {
            Self::Pairing
        } else if has("chưa kết nối agent") {
            Self::AgentConnect
        } else if has("chữ ký") || has("xác minh được phản hồi") {
            Self::AgentAuth
        } else if has("trả lời") {
            Self::AgentReply
        } else if has("giao thức") || has("phản hồi agent") {
            Self::AgentProtocol
        } else if has("đang xử lý") {
            Self::AgentBusy
        } else if has("từ chối lệnh") || has("không xác nhận thao tác") {
            Self::AgentRejected
        } else if has("cuộc gọi") {
            Self::Call
        } else if has("chưa khôi phục") {
            Self::RestoreTimeout
        } else if has("chưa có ip mới") {
            Self::NoNewIp
        } else if has("không thấy adb") || has("thiếu adb") {
            Self::AdbMissing
        } else if has("unauthorized") || has("cho phép gỡ lỗi") {
            Self::Unauthorized
        } else if has("offline") || has("ngoại tuyến") {
            Self::Offline
        } else if has("daemon") || has("adb server") {
            Self::AdbServer
        } else if has("device") || has("điện thoại đã chọn") {
            Self::AdbDevice
        } else if has("trạng thái android") {
            Self::PhoneStatus
        } else if has("gateway") {
            Self::GatewayMismatch
        } else if has("nguồn mạng đã thay đổi") {
            Self::SourceChanged
        } else if has("chọn card") || has("địa chỉ usb") {
            Self::AdapterBind
        } else if has("chờ mạng usb") || has("chưa có ipv4") || has("card mạng usb") {
            Self::NoUsb
        } else if has("permission")
            || has("administrator")
            || has("access is denied")
            || has("os error 5)")
        {
            Self::Permission
        } else if has("dns") || has("phân giải") || has("lookup") || has("11001") {
            Self::Dns
        } else if has("certificate") || has("ssl") || has("tls") || has("chứng thư") {
            Self::Tls
        } else if has("http/") || has("phản hồi ip") {
            Self::Http
        } else if has("timeout") || has("timed out") || has("thời gian chờ") || has("10060") {
            Self::Timeout
        } else if has("kiểm tra được ip") {
            Self::CheckIp
        } else if has("dữ liệu") || has("máy bay") || has("wi-fi") || has("di động") {
            Self::NetworkState
        } else if has("sqlite") || has("database") || has("disk") {
            Self::Storage
        } else if has("glutin") || has("opengl") || has("wgl") || has("graphics") {
            Self::Graphics
        } else if has("simlink đang chạy") {
            Self::AlreadyRunning
        } else {
            Self::Failure
        }
    }
    fn result(view: &View) -> Self {
        if view.ready() {
            return Self::Ok;
        }
        if view.phone.is_some() {
            return Self::NetworkState;
        }
        match view
            .devices
            .iter()
            .find(|d| d.serial == view.id)
            .map(|d| d.state.as_str())
        {
            Some("unauthorized") => Self::Unauthorized,
            Some("offline") => Self::Offline,
            _ => Self::Waiting,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
enum Link {
    Agent,
    Adb,
    AdbFallback,
}
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    Cellular,
    Wifi,
    Other,
    Absent,
}
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
struct State {
    link: Link,
    adb: bool,
    devices: u16,
    selected: bool,
    usb: bool,
    preferred: bool,
    source: Source,
    data: bool,
    wifi: bool,
    air: bool,
    tether: bool,
    measured: bool,
    route: u8,
    airplane_cycle: bool,
    pause: u32,
    tries: u32,
    skip_seen: bool,
    scheduled: bool,
}
impl From<&View> for State {
    fn from(v: &View) -> Self {
        let p = v.phone.as_ref();
        Self {
            link: if v.agent {
                Link::Agent
            } else if v.paired {
                Link::AdbFallback
            } else {
                Link::Adb
            },
            adb: v.adb_found,
            devices: v.devices.len().min(u16::MAX as usize) as u16,
            selected: !v.id.is_empty(),
            usb: v.card.is_some(),
            preferred: v.card.as_ref().is_some_and(|c| c.preferred),
            source: match p {
                Some(ph) if ph.cell() => Source::Cellular,
                Some(ph) if ph.source.starts_with("wlan") => Source::Wifi,
                Some(_) => Source::Other,
                None => Source::Absent,
            },
            data: p.is_some_and(|p| p.data),
            wifi: p.is_some_and(|p| p.wifi),
            air: p.is_some_and(|p| p.airplane),
            tether: p.is_some_and(|p| p.tether),
            measured: !v.ip.ip.is_empty(),
            route: match v.mode {
                Mode::Default => 0,
                Mode::Prefer => 1,
                Mode::Only => 2,
            },
            airplane_cycle: v.cfg.air,
            pause: v.cfg.pause,
            tries: v.cfg.tries,
            skip_seen: v.cfg.skip_seen,
            scheduled: v.next.is_some(),
        }
    }
}
#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Entry {
    at: i64,
    step: Step,
    code: Code,
    ms: u64,
    attempt: u32,
    state: Option<State>,
}
fn append(
    dir: &Path,
    step: Step,
    code: Code,
    state: Option<State>,
    elapsed: Duration,
    attempt: u32,
) {
    let entry = Entry {
        at: Local::now().timestamp_millis(),
        step,
        code,
        ms: elapsed.as_millis() as u64,
        attempt,
        state,
    };
    let Ok(mut line) = serde_json::to_vec(&entry) else {
        return;
    };
    line.push(b'\n');
    let path = dir.join(CURRENT);
    if path
        .metadata()
        .is_ok_and(|m| m.len() + line.len() as u64 > LIMIT)
        && fs::rename(&path, dir.join(PREVIOUS)).is_err()
    {
        return;
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(&line);
    }
}
pub fn system(dir: &Path, step: Step, code: Code) {
    append(dir, step, code, None, Duration::ZERO, 0);
}
pub fn event(dir: &Path, v: &View, step: Step, code: Code, elapsed: Duration, attempt: u32) {
    append(dir, step, code, Some(v.into()), elapsed, attempt);
}
pub fn completed(v: &View, result: &Result<String>, step: Step) -> Code {
    match result {
        Err(s) => Code::error(s),
        Ok(_)
            if matches!(
                step,
                Step::Refresh | Step::UseAgent | Step::UseAdb | Step::Select
            ) =>
        {
            Code::result(v)
        }
        Ok(_) => Code::Ok,
    }
}
#[derive(Default)]
pub struct Monitor(Option<(State, Code)>);
impl Monitor {
    pub fn poll(&mut self, dir: &Path, v: &View, error: Option<&str>, elapsed: Duration) {
        let status = (
            State::from(v),
            error.map(Code::error).unwrap_or_else(|| Code::result(v)),
        );
        if self.0 != Some(status) {
            append(dir, Step::Poll, status.1, Some(status.0), elapsed, 0);
            self.0 = Some(status);
        }
    }
}
fn entries(dir: &Path) -> Vec<Entry> {
    let mut all = Vec::new();
    for name in [PREVIOUS, CURRENT] {
        let Ok(file) = File::open(dir.join(name)) else {
            continue;
        };
        let mut data = Vec::new();
        if file.take(LIMIT).read_to_end(&mut data).is_ok() {
            all.extend(
                data.split(|&b| b == b'\n')
                    .filter_map(|s| serde_json::from_slice::<Entry>(s).ok()),
            );
        }
    }
    all.drain(..all.len().saturating_sub(KEEP));
    all
}
fn windows_build() -> Option<u32> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
    let mut buf = [0u16; 32];
    let mut bytes = std::mem::size_of_val(&buf) as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            net::wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion").as_ptr(),
            net::wide("CurrentBuildNumber").as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    if rc != 0 {
        return None;
    }
    String::from_utf16_lossy(&buf)
        .trim_end_matches('\0')
        .parse()
        .ok()
}
fn render(base: &Path, dir: &Path) -> String {
    use std::fmt::Write;
    let cards = net::adapters();
    let ready = cards
        .iter()
        .filter(|c| !c.local.is_empty() && !c.gw.is_empty())
        .count();
    let yes = |name: &str| base.join(name).is_file();
    let list = entries(dir);
    let mut out = String::from("\u{feff}SimLink / Báo cáo hỗ trợ\r\n");
    let _ = write!(
        out,
        "SimLink {} | Windows build {} | {} | {}\r\n",
        env!("CARGO_PKG_VERSION"),
        windows_build()
            .map(|n| n.to_string())
            .unwrap_or_else(|| "unknown".into()),
        std::env::consts::ARCH,
        Local::now().to_rfc3339()
    );
    let _=write!(out,"Portable={} | Agent marker={} | key present={} | USB pin valid={} | ADB included={} | ADB DLLs={}\r\n",
        yes("portable.flag"),yes("agent.mode"),yes("agent.key"),crate::agent::usb_pin(base).is_ok(),
        yes("platform-tools/adb.exe"),yes("platform-tools/AdbWinApi.dll") && yes("platform-tools/AdbWinUsbApi.dll"));
    let _ = write!(
        out,
        "USB adapters up={} | IPv4 + gateway={} | USB preferred={}\r\n",
        cards.len(),
        ready,
        cards.iter().any(|c| c.preferred)
    );
    let _=write!(out,"Sự kiện gần nhất ({}) theo giờ máy, từ cũ đến mới. Route 0 = mặc định, 1 = ưu tiên, 2 = chỉ USB.\r\n",list.len());
    if list.is_empty() {
        out.push_str("Chưa ghi được sự kiện. Kiểm tra quyền ghi và khởi chạy lại SimLink.\r\n");
    }
    let mut last = None;
    for e in list {
        let Some(t) = Local.timestamp_millis_opt(e.at).single() else {
            continue;
        };
        let _ = write!(
            out,
            "{} | {:?} | {:?} | {}ms",
            t.format("%Y-%m-%d %H:%M:%S%.3f"),
            e.step,
            e.code,
            e.ms
        );
        if e.attempt > 0 {
            let _ = write!(out, " | try={}", e.attempt);
        }
        if let Some(s) = e.state {
            let _ = write!(out, " | {:?}", s.link);
            if last != Some(s) {
                let _=write!(out,"\r\n  adb={} devices={} selected={} usb={} preferred={} route={} source={:?} data={} wifi={} airplane={} tether={} measured={} cycle={} pause={}s tries={} skip_seen={} scheduled={}",
                    s.adb,s.devices,s.selected,s.usb,s.preferred,s.route,s.source,s.data,s.wifi,s.air,s.tether,s.measured,
                    if s.airplane_cycle{"airplane"}else{"data"},s.pause,s.tries,s.skip_seen,s.scheduled);
            }
        }
        last = e.state;
        out.push_str("\r\n");
    }
    out
}
pub fn reveal(path: &Path) {
    let _ = std::process::Command::new("explorer.exe")
        .arg("/select,")
        .arg(path)
        .spawn();
}
pub fn export(base: &Path, dir: &Path) -> Result<PathBuf> {
    let text = render(base, dir);
    for folder in [
        dir.join("Bao-cao"),
        std::env::temp_dir().join("SimLink-Reports"),
    ] {
        if fs::create_dir_all(&folder).is_err() {
            continue;
        }
        for i in 0..10 {
            let path = folder.join(format!(
                "SimLink-Log-{}-{i}.txt",
                Local::now().format("%Y%m%d-%H%M%S-%3f")
            ));
            let mut f = match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(f) => f,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(_) => break,
            };
            if f.write_all(text.as_bytes()).is_ok() {
                return Ok(path);
            }
            break;
        }
    }
    Err("Không ghi được báo cáo. Kiểm tra dung lượng và quyền ghi thư mục.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adb::Device;
    fn scratch(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "simlink-test-{name}-{}-{}",
            std::process::id(),
            Local::now().timestamp_nanos_opt().unwrap()
        ));
        fs::create_dir_all(&p).unwrap();
        p
    }
    #[test]
    fn report_includes_only_typed_diagnostics() {
        let dir = scratch("safe");
        let canary = "PRIVATE_TEST_VALUE";
        let addr = std::net::Ipv4Addr::new(192, 0, 2, 7).to_string();
        let cred = "ce".repeat(32);
        let raw = format!("{canary} {addr} {cred} {}", dir.display());
        for file in [
            "agent.key",
            "config.toml",
            "simlink.log",
            "previous.log",
            "history.sqlite",
            PREVIOUS,
        ] {
            fs::write(dir.join(file), &raw).unwrap();
        }
        let mut v = View {
            agent: true,
            paired: true,
            id: canary.into(),
            note: raw.clone(),
            logs: vec![raw.clone()],
            ..View::default()
        };
        v.ip.ip = addr.clone();
        v.devices.push(Device {
            serial: canary.into(),
            model: raw.clone(),
            state: "unauthorized".into(),
        });
        let mut m = Monitor::default();
        m.poll(&dir, &v, None, Duration::from_millis(10));
        m.poll(&dir, &v, None, Duration::from_millis(20));
        assert_eq!(entries(&dir).len(), 1);
        m.poll(
            &dir,
            &v,
            Some(&format!("Thiếu agent.key. {raw}")),
            Duration::from_millis(30),
        );
        event(
            &dir,
            &v,
            Step::Compare,
            Code::Same,
            Duration::from_secs(2),
            1,
        );
        let file = export(&dir, &dir).unwrap();
        let body = fs::read_to_string(file).unwrap();
        for s in [canary, &addr, &cred, &dir.display().to_string()] {
            assert!(!body.contains(s));
        }
        assert!(
            body.contains("Unauthorized")
                && body.contains("MissingKey")
                && body.contains("Same")
                && body.contains("try=1")
        );
        assert!(!fs::read_to_string(dir.join(CURRENT))
            .unwrap()
            .contains(canary));
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn limited_history_survives_rotation() {
        let dir = scratch("rotate");
        fs::write(dir.join(CURRENT), vec![b' '; LIMIT as usize]).unwrap();
        system(&dir, Step::Startup, Code::Graphics);
        assert!(dir.join(PREVIOUS).is_file());
        for _ in 0..KEEP {
            system(&dir, Step::Poll, Code::AgentConnect);
        }
        let list = entries(&dir);
        assert_eq!(list.len(), KEEP);
        assert_eq!(list[0].code, Code::AgentConnect);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn classify_common_failures() {
        assert_eq!(Code::error("Chưa kết nối Agent."), Code::AgentConnect);
        assert_eq!(
            Code::error("Chưa khôi phục sau 50 giây."),
            Code::RestoreTimeout
        );
        assert_eq!(Code::error("USB device unauthorized"), Code::Unauthorized);
        assert_eq!(
            Code::error("Cần mở SimLink bằng Run as administrator"),
            Code::Permission
        );
        assert_eq!(
            Code::error("Không kiểm tra được IP qua USB. DNS"),
            Code::Dns
        );
        assert_eq!(Code::error("unexpected input"), Code::Failure);
        assert_eq!(Code::error("socket (os error 10060)"), Code::OsError(10060));
        assert_eq!(Code::error("http/1.1 429 extra"), Code::HttpStatus(429));
    }
}
