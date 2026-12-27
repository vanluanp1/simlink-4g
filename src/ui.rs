use crate::{
    engine::{Action, Client, View},
    route::Mode,
    store::Settings,
};
use eframe::egui::{epaint::PathShape, *};
use std::{
    path::PathBuf,
    sync::atomic::Ordering,
    time::{Duration, Instant},
};
const BG: Color32 = Color32::from_rgb(12, 18, 28);
const PANEL: Color32 = Color32::from_rgb(20, 29, 43);
const ELEV: Color32 = Color32::from_rgb(30, 43, 60);
const LINE: Color32 = Color32::from_rgb(42, 57, 74);
const INK: Color32 = Color32::from_rgb(237, 244, 251);
const SUB: Color32 = Color32::from_rgb(157, 176, 197);
const MINT: Color32 = Color32::from_rgb(74, 224, 189);
const AMBER: Color32 = Color32::from_rgb(255, 192, 111);
const BLUE: Color32 = Color32::from_rgb(128, 188, 255);
const RED: Color32 = Color32::from_rgb(255, 133, 141);
const AQUA: Color32 = Color32::from_rgb(15, 58, 58);

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn draw(p: &Painter, r: Rect, fill: Color32, border: Color32, radius: u8) {
    p.rect(
        r,
        radius,
        fill,
        Stroke::new(1.0_f32, border),
        StrokeKind::Inside,
    );
}
fn font(size: f32, bold: bool) -> FontId {
    if bold {
        FontId::new(size, FontFamily::Name("strong".into()))
    } else {
        FontId::proportional(size)
    }
}
fn text(p: &Painter, x: f32, y: f32, size: f32, c: Color32, b: bool, t: impl ToString) {
    p.text(
        pos2(x, y),
        Align2::LEFT_CENTER,
        t.to_string(),
        font(size, b),
        c,
    );
}
fn right(p: &Painter, x: f32, y: f32, size: f32, c: Color32, b: bool, t: impl ToString) {
    p.text(
        pos2(x, y),
        Align2::RIGHT_CENTER,
        t.to_string(),
        font(size, b),
        c,
    );
}
fn line(p: &Painter, x: f32, y: f32, x2: f32, y2: f32, c: Color32) {
    p.line_segment([pos2(x, y), pos2(x2, y2)], Stroke::new(1.0_f32, c));
}
fn dot(p: &Painter, x: f32, y: f32, c: Color32) {
    p.circle_filled(pos2(x, y), 7., c.gamma_multiply(0.13));
    p.circle_filled(pos2(x, y), 3.5, c);
}
fn logo(p: &Painter, x: f32, y: f32) {
    for i in 0..3 {
        let h = 9. + i as f32 * 7.;
        p.rect_filled(rect(x + i as f32 * 9., y + 24. - h, 6., h), 3, MINT);
    }
}
fn hit(ui: &Ui, r: Rect, label: &str, enabled: bool) -> Response {
    let resp = ui.interact(
        r,
        ui.make_persistent_id((label, r.left() as i32, r.top() as i32)),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    }
}
fn button(ui: &Ui, r: Rect, label: &str, primary: bool, enabled: bool) -> bool {
    let rep = hit(ui, r, label, enabled);
    let (fill, ink, border) = if !enabled {
        (ELEV, SUB.gamma_multiply(0.55), LINE)
    } else if primary {
        (
            if rep.hovered() {
                Color32::from_rgb(119, 245, 212)
            } else {
                MINT
            },
            BG,
            MINT,
        )
    } else {
        (if rep.hovered() { LINE } else { ELEV }, INK, LINE)
    };
    draw(ui.painter(), r, fill, border, 9);
    ui.painter().text(
        r.center(),
        Align2::CENTER_CENTER,
        label,
        font(14., true),
        ink,
    );
    rep.clicked() && enabled
}
fn link(ui: &Ui, x: f32, y: f32, t: &str) -> bool {
    let r = rect(x - 105., y - 15., 105., 30.);
    let rep = hit(ui, r, t, true);
    right(
        ui.painter(),
        x,
        y,
        13.,
        if rep.hovered() { INK } else { MINT },
        true,
        t,
    );
    rep.clicked()
}
fn hhmmss(secs: u64) -> String {
    format!("{:02}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
}
fn clean(s: &str, len: usize) -> String {
    if s.is_empty() {
        return "—".into();
    }
    if s.chars().count() > len {
        format!("{}…", s.chars().take(len).collect::<String>())
    } else {
        s.into()
    }
}
fn tile(ui: &mut Ui, h: f32) -> Rect {
    ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover())
        .0
}
fn configure(ctx: &Context) {
    let mut f = FontDefinitions::default();
    let mut fam = f.families[&FontFamily::Proportional].clone();
    let fonts = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into()))
        .join("Fonts");
    for (name, file) in [("Segoe", "segoeui.ttf"), ("Bold", "segoeuib.ttf")] {
        if let Ok(data) = std::fs::read(fonts.join(file)) {
            f.font_data
                .insert(name.into(), FontData::from_owned(data).into());
            if name == "Segoe" {
                f.families
                    .get_mut(&FontFamily::Proportional)
                    .unwrap()
                    .insert(0, name.into());
            } else {
                fam.insert(0, name.into())
            }
        }
    }
    f.families.insert(FontFamily::Name("strong".into()), fam);
    ctx.set_fonts(f);
    let mut vis = Visuals::dark();
    vis.override_text_color = Some(INK);
    vis.panel_fill = BG;
    vis.window_fill = PANEL;
    vis.extreme_bg_color = BG;
    vis.selection.bg_fill = AQUA;
    vis.widgets.active.bg_fill = AQUA;
    vis.widgets.hovered.bg_fill = LINE;
    vis.widgets.hovered.fg_stroke = Stroke::new(1.5_f32, MINT);
    vis.widgets.inactive.bg_fill = ELEV;
    vis.widgets.inactive.fg_stroke = Stroke::new(1.5_f32, INK);
    vis.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
    ctx.set_theme(Theme::Dark);
    ctx.set_visuals(vis);
    ctx.style_mut(|s| {
        s.text_styles.insert(TextStyle::Body, font(15., false));
        s.text_styles.insert(TextStyle::Button, font(14., true));
        s.spacing.item_spacing = vec2(8., 12.);
        s.spacing.interact_size.y = 24.;
    });
}
#[derive(Clone, Copy, PartialEq)]
enum Confirm {
    Adb,
    Clear,
    Exclusive,
    Air,
    Schedule,
}
pub struct App {
    client: Client,
    v: View,
    edit: Settings,
    dir: PathBuf,
    tab: usize,
    started: Instant,
    toast: Option<(Instant, String)>,
    confirm: Option<Confirm>,
    waiting: bool,
    first: bool,
    capture: Option<PathBuf>,
    shot: bool,
    search: String,
}
impl App {
    pub fn new(ctx: &Context, base: PathBuf, dir: PathBuf) -> Self {
        configure(ctx);
        let capture = if cfg!(feature = "qa") {
            std::env::var_os("SIMLINK_QA_SCREEN").map(PathBuf::from)
        } else {
            None
        };
        let tab = std::env::var("SIMLINK_QA_TAB")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0)
            .min(4);
        Self {
            client: Client::start(base, dir.clone()),
            edit: Settings::load(&dir),
            v: View::default(),
            dir,
            tab,
            started: Instant::now(),
            toast: None,
            confirm: None,
            waiting: true,
            first: true,
            capture,
            shot: false,
            search: String::new(),
        }
    }
    fn idle(&self) -> bool {
        !self.waiting && self.v.busy.is_empty()
    }
    fn dispatch(&mut self, a: Action) {
        if self.client.send.send(a).is_ok() {
            self.waiting = true;
            self.toast = None;
        }
    }
    fn toast(&mut self, s: &str) {
        self.toast = Some((Instant::now(), s.into()))
    }
    fn copy(&mut self, ui: &Ui, s: String) {
        ui.ctx().copy_text(s);
        self.toast("Đã sao chép vào bộ nhớ tạm.")
    }
    fn open_dir(&self) {
        let _ = std::process::Command::new("explorer.exe")
            .arg(&self.dir)
            .spawn();
    }
    fn header(&mut self, ctx: &Context) {
        TopBottomPanel::top("nav")
            .show_separator_line(false)
            .frame(Frame::new().fill(PANEL))
            .exact_height(68.)
            .show(ctx, |ui| {
                let r = ui.max_rect();
                let p = ui.painter().clone();
                let x = r.left() + 28.;
                let y = r.center().y;
                logo(&p, x, y - 13.);
                text(&p, x + 35., y - 1., 23., INK, true, "SimLink");
                text(&p, x + 125., y, 13., MINT, true, "4G");
                let mut pos = x + 185.;
                for (i, (t, w)) in [
                    ("Tổng quan", 107.),
                    ("Thiết bị", 88.),
                    ("Lịch sử", 86.),
                    ("Cài đặt", 85.),
                    ("Nhật ký", 86.),
                ]
                .into_iter()
                .enumerate()
                {
                    let area = rect(pos, r.top() + 1., w, 65.);
                    let rep = hit(ui, area, t, true);
                    let active = self.tab == i;
                    p.text(
                        area.center(),
                        Align2::CENTER_CENTER,
                        t,
                        font(14.5, true),
                        if active {
                            MINT
                        } else if rep.hovered() {
                            INK
                        } else {
                            SUB
                        },
                    );
                    if active {
                        p.rect_filled(rect(pos + 12., r.bottom() - 3., w - 24., 3.), 1, MINT);
                    }
                    if rep.clicked() {
                        self.tab = i
                    }
                    pos += w;
                }
                let on = self.v.ready();
                let c = if on { MINT } else { AMBER };
                dot(&p, r.right() - 151., y, c);
                text(
                    &p,
                    r.right() - 137.,
                    y,
                    14.,
                    c,
                    true,
                    if on {
                        "4G qua USB"
                    } else if self.waiting {
                        "Đang kiểm tra"
                    } else {
                        "Chưa sẵn sàng"
                    },
                );
            });
        TopBottomPanel::bottom("status")
            .show_separator_line(false)
            .frame(Frame::new().fill(PANEL))
            .exact_height(41.)
            .show(ctx, |ui| {
                let r = ui.max_rect();
                let p = ui.painter();
                let y = r.center().y;
                let (t, c) = if let Some((_, s)) = self
                    .toast
                    .as_ref()
                    .filter(|(t, _)| t.elapsed().as_secs() < 4)
                {
                    (s.as_str(), MINT)
                } else if !self.v.busy.is_empty() {
                    (self.v.busy.as_str(), BLUE)
                } else if self.waiting {
                    ("Đang cập nhật…", BLUE)
                } else if !self.v.note.is_empty() {
                    (self.v.note.as_str(), if self.v.error { AMBER } else { SUB })
                } else {
                    (self.v.reason(), SUB)
                };
                dot(p, r.left() + 29., y, c);
                text(
                    p,
                    r.left() + 44.,
                    y,
                    13.,
                    c,
                    false,
                    clean(t, ((r.width() - 250.) / 7.5) as usize),
                );
                right(
                    p,
                    r.right() - 25.,
                    y,
                    13.,
                    SUB,
                    false,
                    format!(
                        concat!("Phiên  {}    ·    v", env!("CARGO_PKG_VERSION")),
                        hhmmss(self.started.elapsed().as_secs())
                    ),
                );
            });
    }
    fn hero(&mut self, ui: &Ui, r: Rect) {
        let p = ui.painter().clone();
        let x = r.left() + 25.;
        let y = r.top();
        let end = r.right() - 24.;
        draw(
            &p,
            r,
            Color32::from_rgb(15, 40, 48),
            Color32::from_rgb(32, 75, 81),
            16,
        );
        let art = p.with_clip_rect(r.shrink(3.).intersect(ui.clip_rect()));
        for n in 0..21 {
            let points = (0..=100)
                .map(|i| {
                    let k = i as f32 / 100.;
                    let offset = n as f32;
                    pos2(
                        r.right() - r.width() * 0.43 * (1. - k),
                        y + 117. + offset * 3.7
                            - (k * 5.9 + offset * 0.083).sin() * 38. * k
                            - k * 58.,
                    )
                })
                .collect::<Vec<_>>();
            art.add(PathShape::line(
                points,
                Stroke::new(
                    0.85_f32,
                    Color32::from_rgba_unmultiplied(51, 215, 182, 24 + n * 2),
                ),
            ));
        }
        text(&p, x, y + 33., 13., MINT, true, "IPv4 CÔNG KHAI");
        let live = self.v.ready() && !self.v.ip.ip.is_empty();
        let ip = if live {
            self.v.ip.ip.as_str()
        } else if !self.idle() {
            "Đang đo…"
        } else {
            "Chưa có IP"
        };
        let ip_rect = p.text(
            pos2(x, y + 82.),
            Align2::LEFT_CENTER,
            ip,
            font(42., true),
            INK,
        );
        if live {
            let rr = rect(ip_rect.right() + 15., y + 65., 34., 34.);
            let resp = hit(ui, rr, "copy", true).on_hover_text("Sao chép IPv4");
            draw(&p, rr, if resp.hovered() { LINE } else { AQUA }, LINE, 8);
            for i in [0., 4.] {
                draw(
                    &p,
                    rect(rr.left() + 9. + i, rr.top() + 8. + i, 12., 13.),
                    AQUA,
                    MINT,
                    2,
                )
            }
            if resp.clicked() {
                self.copy(ui, self.v.ip.ip.clone())
            }
        }
        let org = [self.v.ip.org.as_str(), self.v.ip.country.as_str()]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("  ·  ");
        let sub = if live {
            format!(
                "{}   ·   {}",
                if org.is_empty() {
                    "Đã xác minh qua USB".into()
                } else {
                    org
                },
                self.v.ip.time
            )
        } else if self.waiting {
            "Đang xác minh đường truyền…".into()
        } else {
            self.v.reason().into()
        };
        text(
            &p,
            x,
            y + 128.,
            14.,
            if live { INK } else { AMBER },
            false,
            clean(&sub, ((r.width() - 44.) / 7.6) as usize),
        );
        text(
            &p,
            x,
            y + 155.,
            13.,
            SUB,
            false,
            if live && !self.v.ip.v6.is_empty() {
                format!("IPv6    {}", self.v.ip.v6)
            } else if self.v.ready() {
                "IPv6    Chưa có địa chỉ công khai".into()
            } else {
                "Xem mục Thiết bị để kiểm tra kết nối.".into()
            },
        );
        let free = self.idle();
        if button(
            ui,
            rect(x, y + 187., 132., 43.),
            "Kiểm tra IP",
            false,
            free && self.v.ready(),
        ) {
            self.dispatch(Action::Check)
        }
        if !self.v.ready() && free {
            if button(
                ui,
                rect(x + 144., y + 187., 149., 43.),
                "Mở thiết bị",
                true,
                true,
            ) {
                self.tab = 1
            }
        } else if !free && self.v.rotating {
            if button(
                ui,
                rect(x + 144., y + 187., 149., 43.),
                "Dừng thử lại",
                false,
                true,
            ) {
                self.client.cancel.store(true, Ordering::SeqCst);
                self.toast("Đang dừng sau khi phục hồi kết nối.")
            }
        } else if button(
            ui,
            rect(x + 144., y + 187., 149., 43.),
            "Đổi IP 4G",
            true,
            free && self.v.ready(),
        ) {
            if self.v.cfg.air {
                self.confirm = Some(Confirm::Air)
            } else {
                self.dispatch(Action::Rotate)
            }
        }
        if r.width() > 490. {
            right(
                &p,
                end,
                y + 209.,
                13.,
                SUB,
                false,
                if self.v.cfg.air {
                    "Chế độ máy bay"
                } else {
                    "Dữ liệu di động"
                },
            );
        }
    }
    fn connection(&mut self, ui: &Ui, r: Rect) {
        let p = ui.painter().clone();
        let x = r.left() + 21.;
        let end = r.right() - 21.;
        let y = r.top();
        draw(&p, r, PANEL, LINE, 16);
        text(&p, x, y + 31., 17., INK, true, "Kết nối");
        if link(ui, end, y + 31., "Chi tiết  ›") {
            self.tab = 1
        }
        let ph = self.v.phone.clone().unwrap_or_default();
        let card = self.v.card.clone().unwrap_or_default();
        let linked = self.v.phone.is_some();
        let device = if linked {
            format!("{}  {}", ph.brand, ph.model)
        } else {
            "Chưa kết nối".into()
        };
        line(&p, x, y + 56., end, y + 56., LINE);
        let route = if self.v.card.is_none() {
            "Chưa có USB"
        } else if card.preferred {
            "USB 4G"
        } else {
            "Mạng khác"
        };
        let info = [
            ("Điện thoại", device, INK),
            (
                if self.v.agent { "SimLink Agent" } else { "ADB" },
                if linked {
                    if self.v.agent {
                        "Đã ghép • USB".into()
                    } else {
                        "Đã cấp quyền".into()
                    }
                } else {
                    "Chưa kết nối".into()
                },
                if linked { MINT } else { AMBER },
            ),
            (
                "Chia sẻ USB",
                if self.v.card.is_some() {
                    card.name
                } else {
                    "Chưa có mạng".into()
                },
                if self.v.card.is_some() { INK } else { AMBER },
            ),
            (
                "Nguồn Internet",
                if ph.cell() {
                    ph.radio.split(',').next().unwrap_or("4G").to_string()
                } else if ph.source.starts_with("wlan") {
                    "Wi-Fi".into()
                } else {
                    "Chưa xác định".into()
                },
                if ph.cell() { MINT } else { AMBER },
            ),
            (
                "Windows ưu tiên",
                route.into(),
                if card.preferred { MINT } else { AMBER },
            ),
        ];
        for (i, (k, v, c)) in info.iter().enumerate() {
            let yy = y + 81. + i as f32 * 36.;
            text(&p, x, yy, 14., SUB, false, k);
            right(&p, end, yy, 14., *c, true, clean(v, 22));
        }
    }
    fn dashboard(&mut self, ui: &mut Ui) {
        let top = tile(ui, 252.);
        let split = top.left() + top.width() * 0.602;
        self.hero(
            ui,
            Rect::from_min_max(top.min, pos2(split - 7., top.bottom())),
        );
        self.connection(ui, Rect::from_min_max(pos2(split + 7., top.top()), top.max));
        let r = tile(ui, 88.);
        let p = ui.painter().clone();
        draw(&p, r, PANEL, LINE, 14);
        let st = &self.v.stats;
        let rate = if st.tries > 0 {
            format!("{:.0}%", 100. * st.success as f32 / st.tries as f32)
        } else {
            "—".into()
        };
        let rows = [
            ("Đổi IP thành công", st.success.to_string(), MINT),
            ("IP khác nhau", st.unique.to_string(), INK),
            ("Tỷ lệ thay đổi", rate, INK),
        ];
        let unit = (r.width() - 290.) / 3.;
        for (i, (k, v, c)) in rows.iter().enumerate() {
            let x = r.left() + unit * i as f32 + 21.;
            text(&p, x, r.top() + 24., 13., SUB, false, k);
            text(&p, x, r.top() + 56., 24., *c, true, v);
            line(
                &p,
                x + unit - 21.,
                r.top() + 18.,
                x + unit - 21.,
                r.bottom() - 18.,
                LINE,
            )
        }
        let x = r.right() - 270.;
        let next = self.v.next;
        text(&p, x, r.top() + 24., 13., SUB, false, "Đổi IP tự động");
        let title = if let Some(n) = next {
            hhmmss(n.saturating_duration_since(Instant::now()).as_secs())
        } else {
            format!("{} phút / lần", self.v.cfg.minutes)
        };
        text(
            &p,
            x,
            r.top() + 55.,
            18.,
            if next.is_some() { MINT } else { INK },
            true,
            title,
        );
        if button(
            ui,
            rect(r.right() - 121., r.top() + 25., 101., 38.),
            if next.is_some() {
                "Dừng lịch"
            } else {
                "Bật lịch"
            },
            false,
            self.idle() && (self.v.ready() || next.is_some()),
        ) {
            if next.is_some() {
                self.dispatch(Action::Auto(false))
            } else {
                self.confirm = Some(Confirm::Schedule)
            }
        }
        self.table(ui, true);
    }
    fn table(&mut self, ui: &mut Ui, compact: bool) {
        if !compact {
            let top = tile(ui, 49.);
            text(
                ui.painter(),
                top.left(),
                top.center().y,
                23.,
                INK,
                true,
                "Lịch sử IP",
            );
            let mut filter = ui.new_child(UiBuilder::new().max_rect(rect(
                top.left() + 157.,
                top.top() + 10.,
                226.,
                34.,
            )));
            filter.add(
                TextEdit::singleline(&mut self.search)
                    .hint_text("Lọc IP hoặc kết quả…")
                    .desired_width(208.),
            );
            let end = top.right();
            let y = top.top() + 5.;
            if button(
                ui,
                rect(end - 398., y, 132., 37.),
                "Mở thư mục",
                false,
                true,
            ) {
                self.open_dir()
            }
            let ok = self.idle() && !self.v.records.is_empty();
            if button(ui, rect(end - 255., y, 118., 37.), "Xuất CSV", true, ok) {
                self.dispatch(Action::Export)
            }
            if button(ui, rect(end - 126., y, 126., 37.), "Xóa lịch sử", false, ok) {
                self.confirm = Some(Confirm::Clear)
            }
        }
        let query = self.search.to_lowercase();
        let rows = self
            .v
            .records
            .iter()
            .filter(|r| {
                compact
                    || query.is_empty()
                    || r.before.contains(&query)
                    || r.after.contains(&query)
                    || r.result.to_lowercase().contains(&query)
            })
            .take(if compact { 3 } else { 500 })
            .collect::<Vec<_>>();
        let h = if compact {
            204.
        } else {
            (98. + rows.len() as f32 * 38.).max(210.)
        };
        let r = tile(ui, h);
        let p = ui.painter().clone();
        let y = r.top();
        let x = r.left() + 21.;
        let w = r.width() - 42.;
        draw(&p, r, PANEL, LINE, 14);
        text(
            &p,
            x,
            y + 27.,
            16.,
            INK,
            true,
            if compact {
                "Hoạt động gần đây"
            } else {
                "500 bản ghi gần nhất của thiết bị"
            },
        );
        if compact && link(ui, r.right() - 22., y + 27., "Xem tất cả  ›") {
            self.tab = 2
        }
        let pos = [0., 0.218, 0.405, 0.596, 0.735, 0.85];
        for (i, k) in [
            "Thời gian",
            "IP trước",
            "IP sau",
            "Phương thức",
            "Thời lượng",
            "Kết quả",
        ]
        .iter()
        .enumerate()
        {
            text(&p, x + w * pos[i], y + 63., 13., SUB, false, k)
        }
        line(&p, x, y + 82., x + w, y + 82., LINE);
        if rows.is_empty() {
            p.text(
                pos2(r.center().x, y + 139.),
                Align2::CENTER_CENTER,
                if compact {
                    "Chọn “Kiểm tra IP” hoặc “Đổi IP 4G” để lưu kết quả tại đây."
                } else {
                    "Chưa có bản ghi phù hợp."
                },
                font(14., false),
                SUB,
            );
        }
        let mut copy = None;
        for (i, row) in rows.iter().enumerate() {
            let yy = y + 103. + i as f32 * 38.;
            if yy < ui.clip_rect().top() - 20. || yy > ui.clip_rect().bottom() + 20. {
                continue;
            }
            let c = match row.result.as_str() {
                "Đã đổi" => MINT,
                "Lỗi" => RED,
                "Đã đo" => BLUE,
                _ => AMBER,
            };
            for (j, v) in [
                row.time.clone(),
                row.before.clone(),
                row.after.clone(),
                row.method.clone(),
                format!("{} giây", row.seconds),
                row.result.clone(),
            ]
            .iter()
            .enumerate()
            {
                let xx = x + w * pos[j];
                text(
                    &p,
                    xx,
                    yy,
                    13.5,
                    if j == 5 {
                        c
                    } else if j == 1 || j == 2 {
                        INK
                    } else {
                        SUB
                    },
                    j == 5,
                    clean(v, 25),
                );
                if (j == 1 || j == 2)
                    && !v.is_empty()
                    && hit(ui, rect(xx, yy - 14., 131., 28.), v, true)
                        .on_hover_text("Sao chép IP")
                        .clicked()
                {
                    copy = Some(v.clone())
                }
                if j == 5 {
                    hit(ui, rect(xx, yy - 14., 100., 28.), v, false).on_hover_text(&row.detail);
                }
            }
        }
        if let Some(s) = copy {
            self.copy(ui, s)
        }
    }
    fn device(&mut self, ui: &mut Ui) {
        let r = tile(ui, 48.);
        let end = r.right();
        let x = r.left();
        text(
            ui.painter(),
            x,
            r.center().y,
            23.,
            INK,
            true,
            "Thiết bị Android",
        );
        if button(
            ui,
            rect(end - 132., r.top() + 4., 132., 38.),
            "Quét lại USB",
            false,
            self.idle(),
        ) {
            self.dispatch(Action::Refresh)
        }
        if self.v.paired {
            let r = tile(ui, 82.);
            let p = ui.painter().clone();
            draw(&p, r, PANEL, LINE, 15);
            let agent = self.v.agent;
            let y = r.top();
            let allowed = self.v.mode == Mode::Default;
            dot(&p, x + 26., y + 26., if agent { MINT } else { AMBER });
            text(
                &p,
                x + 40.,
                y + 26.,
                16.,
                INK,
                true,
                if agent {
                    "1  ·  SimLink Agent"
                } else {
                    "2  ·  ADB dự phòng"
                },
            );
            let hint = if !allowed {
                "Chọn mạng Mặc định bên dưới trước khi chuyển kết nối."
            } else if agent {
                "Dùng ADB nếu Agent không phản hồi. PC mới cần được OPPO cấp quyền."
            } else {
                "Chỉ dùng cho phiên này. Khi mở lại, SimLink sẽ dùng Agent."
            };
            text(&p, x + 22., y + 55., 14., SUB, false, hint);
            if button(
                ui,
                rect(end - 221., y + 20., 200., 42.),
                if agent {
                    "Dùng ADB dự phòng"
                } else {
                    "Quay lại Agent"
                },
                !agent || !self.v.ready(),
                self.idle() && allowed,
            ) {
                if agent {
                    self.confirm = Some(Confirm::Adb);
                } else {
                    self.dispatch(Action::UseAgent(true));
                }
            }
        }
        let r = tile(
            ui,
            if self.v.devices.len() > 2 {
                58. + self.v.devices.len() as f32 * 65.
            } else {
                188.
            },
        );
        let p = ui.painter().clone();
        draw(&p, r, PANEL, LINE, 15);
        text(
            &p,
            x + 22.,
            r.top() + 26.,
            14.,
            if self.v.ready() { MINT } else { AMBER },
            true,
            self.v.reason(),
        );
        if self.v.devices.is_empty() {
            text(
                &p,
                x + 22.,
                r.top() + 82.,
                15.,
                SUB,
                false,
                if self.v.agent {
                    "Mở Agent trên điện thoại. Chọn Khôi phục chia sẻ USB nếu Windows chưa nhận mạng."
                } else {
                    "Cắm cáp dữ liệu, bật gỡ lỗi USB và xác nhận khóa của PC trên Android."
                },
            )
        }
        for (i, d) in self.v.devices.clone().iter().enumerate() {
            let y = r.top() + 53. + i as f32 * 65.;
            let current = d.serial == self.v.id;
            let rr = rect(x + 15., y, r.width() - 30., 56.);
            draw(
                &p,
                rr,
                if current { AQUA } else { ELEV },
                if current { MINT } else { LINE },
                9,
            );
            dot(
                &p,
                x + 37.,
                y + 28.,
                if d.state == "device" || d.state == "agent" {
                    MINT
                } else {
                    AMBER
                },
            );
            text(&p, x + 54., y + 28., 16., INK, true, clean(&d.model, 21));
            text(
                &p,
                x + 258.,
                y + 28.,
                14.,
                SUB,
                false,
                format!("USB   {}", clean(&d.serial, 24)),
            );
            text(
                &p,
                end - 344.,
                y + 28.,
                14.,
                INK,
                false,
                match d.state.as_str() {
                    "agent" => "Agent qua USB",
                    "device" => "ADB đã cấp quyền",
                    "unauthorized" => "Cần cho phép ADB",
                    _ => "Ngoại tuyến",
                },
            );
            if current {
                right(&p, end - 40., y + 28., 14., MINT, true, "Đang chọn")
            } else if button(
                ui,
                rect(end - 149., y + 10., 115., 36.),
                "Chọn máy",
                false,
                self.idle() && self.v.mode == Mode::Default,
            ) {
                self.dispatch(Action::Select(d.serial.clone()))
            }
        }
        let r = tile(ui, 185.);
        let ph = self.v.phone.clone().unwrap_or_default();
        let c = self.v.card.clone().unwrap_or_default();
        draw(&p, r, PANEL, LINE, 15);
        let y = r.top();
        let mid = r.center().x;
        let values = [
            ("Phiên bản", format!("Android {}    {}", ph.android, ph.os)),
            ("SIM", ph.operators.clone()),
            ("Pin", format!("{}%    ·    {} °C", ph.battery, ph.temp)),
            ("Nguồn chia sẻ", ph.source.clone()),
            ("Card USB", format!("{}    #{}", c.name, c.idx)),
            ("IPv4 cục bộ", c.local.clone()),
        ];
        for (i, (name, val)) in values.iter().enumerate() {
            let xx = if i < 3 { x + 23. } else { mid + 21. };
            let yy = y + 29. + (i % 3) as f32 * 34.;
            text(&p, xx, yy, 14., SUB, false, name);
            text(
                &p,
                xx + 158.,
                yy,
                14.,
                INK,
                true,
                if self.v.phone.is_some() && (i < 4 || self.v.card.is_some()) {
                    clean(val, 30)
                } else {
                    "—".into()
                },
            );
        }
        let ok = self.idle() && self.v.phone.is_some();
        if button(
            ui,
            rect(x + 22., y + 130., 208., 40.),
            "Chuyển sang SIM 4G",
            true,
            ok,
        ) {
            self.dispatch(Action::Cell)
        }
        if button(
            ui,
            rect(x + 242., y + 130., 192., 40.),
            "Bật chia sẻ USB",
            false,
            ok && !ph.tether && !self.v.agent,
        ) {
            self.dispatch(Action::Usb)
        }
        text(
            &p,
            mid + 21.,
            y + 150.,
            13.,
            SUB,
            false,
            "Chuyển sang SIM sẽ tắt Wi-Fi trên điện thoại.",
        );
        let r = tile(ui, 138.);
        let y = r.top();
        draw(&p, r, PANEL, LINE, 15);
        text(&p, x + 22., y + 27., 16., INK, true, "Đường truyền cho PC");
        for (i, m) in [Mode::Default, Mode::Prefer, Mode::Only]
            .into_iter()
            .enumerate()
        {
            let selected = m == self.v.mode;
            if button(
                ui,
                rect(x + 22. + i as f32 * 164., y + 53., 152., 38.),
                m.name(),
                selected,
                self.idle() && (self.v.ready() || m == Mode::Default),
            ) && !selected
            {
                if m == Mode::Only {
                    self.confirm = Some(Confirm::Exclusive)
                } else {
                    self.dispatch(Action::Mode(m))
                }
            }
        }
        text(&p,x+22.,y+116.,13.,SUB,false,"Cần quyền quản trị để đổi ưu tiên IPv4 hoặc chặn các mạng khác. Đóng ứng dụng để trở về cấu hình cũ.");
        right(
            &p,
            end - 22.,
            y + 71.,
            14.,
            if c.preferred { MINT } else { AMBER },
            true,
            if c.preferred {
                "Windows đang ưu tiên USB"
            } else {
                "Windows chưa ưu tiên USB"
            },
        );
    }
    fn settings(&mut self, ui: &mut Ui) {
        let r = tile(ui, 47.);
        let p = ui.painter().clone();
        text(&p, r.left(), r.center().y, 23., INK, true, "Cài đặt");
        if button(
            ui,
            rect(r.right() - 142., r.top() + 4., 142., 38.),
            "Lưu cài đặt",
            true,
            self.idle(),
        ) {
            self.dispatch(Action::Save(self.edit.clone()))
        }
        let panel = tile(ui, 207.);
        let x = panel.left() + 22.;
        let y = panel.top();
        draw(&p, panel, PANEL, LINE, 15);
        text(&p, x, y + 29., 17., INK, true, "Cách đổi IP");
        if button(
            ui,
            rect(x, y + 58., 171., 37.),
            "Chế độ máy bay",
            self.edit.air,
            true,
        ) {
            self.edit.air = true
        }
        if button(
            ui,
            rect(x + 181., y + 58., 161., 37.),
            "Dữ liệu di động",
            !self.edit.air,
            true,
        ) {
            self.edit.air = false
        }
        text(
            &p,
            x + 368.,
            y + 76.,
            13.5,
            if self.edit.air { AMBER } else { SUB },
            false,
            if self.edit.air {
                "Tạm ngắt cả hai SIM, gồm cuộc gọi và SMS."
            } else {
                "Chỉ ngắt dữ liệu. Nhà mạng có thể giữ nguyên IP."
            },
        );
        control(
            ui,
            x,
            y + 128.,
            "Thời gian ngắt",
            &mut self.edit.pause,
            2..=30,
            "giây",
        );
        control(
            ui,
            panel.center().x + 15.,
            y + 128.,
            "Số lần thử tối đa",
            &mut self.edit.tries,
            1..=5,
            "lần",
        );
        check(
            ui,
            x,
            y + 175.,
            &mut self.edit.skip_seen,
            "Thử lại nếu IP đã xuất hiện trong lịch sử của điện thoại này",
        );
        let panel = tile(ui, 134.);
        let y = panel.top();
        draw(&p, panel, PANEL, LINE, 15);
        text(&p, x, y + 29., 17., INK, true, "Lịch đổi IP");
        control(
            ui,
            x,
            y + 72.,
            "Khoảng cách",
            &mut self.edit.minutes,
            1..=1440,
            "phút",
        );
        control(
            ui,
            panel.center().x + 15.,
            y + 72.,
            "Giới hạn mỗi lịch",
            &mut self.edit.limit,
            1..=1000,
            "lượt",
        );
        text(
            &p,
            x,
            y + 110.,
            13.,
            SUB,
            false,
            "Lịch chỉ chạy khi ứng dụng đang mở và tự dừng sau 3 lượt lỗi liên tiếp.",
        );
        let panel = tile(ui, 139.);
        let y = panel.top();
        draw(&p, panel, PANEL, LINE, 15);
        text(
            &p,
            x,
            y + 29.,
            17.,
            INK,
            true,
            "Khi cắm lại điện thoại đã chọn",
        );
        if self.v.agent {
            text(
                &p,
                x,
                y + 68.,
                14.,
                MINT,
                false,
                "Agent trên điện thoại tự yêu cầu chia sẻ USB khi phát hiện cáp.",
            );
        } else {
            check(
                ui,
                x,
                y + 68.,
                &mut self.edit.auto_usb,
                "Yêu cầu tự bật chia sẻ mạng USB nếu Android hỗ trợ",
            );
        }
        check(
            ui,
            x,
            y + 106.,
            &mut self.edit.auto_cell,
            "Tắt Wi-Fi và bật dữ liệu di động trên điện thoại",
        );
        if self.edit != self.v.cfg {
            text(
                &p,
                r.right() - 350.,
                r.center().y,
                13.,
                AMBER,
                false,
                "Có thay đổi chưa lưu",
            )
        }
    }
    fn logs(&mut self, ui: &mut Ui) {
        let r = tile(ui, 48.);
        text(
            ui.painter(),
            r.left(),
            r.center().y,
            23.,
            INK,
            true,
            "Nhật ký ứng dụng",
        );
        if button(
            ui,
            rect(r.right() - 185., r.top() + 4., 185., 38.),
            "Mở thư mục dữ liệu",
            false,
            true,
        ) {
            self.open_dir()
        }
        let r = tile(ui, 104.);
        let p = ui.painter().clone();
        draw(&p, r, PANEL, LINE, 15);
        let x = r.left() + 22.;
        let y = r.top();
        text(&p, x, y + 24., 17., INK, true, "Báo cáo hỗ trợ");
        text(
            &p,
            x,
            y + 51.,
            14.,
            SUB,
            false,
            "Chỉ gửi tệp .txt đã xuất. Báo cáo không chứa IP, mã thiết bị hay khóa ghép.",
        );
        if self.v.report_error {
            text(
                &p,
                x,
                y + 78.,
                14.,
                AMBER,
                false,
                "Không thể ghi báo cáo. Kiểm tra dung lượng và quyền ghi.",
            );
        } else if let Some(file) = &self.v.report {
            let name = file.file_name().unwrap_or_default().to_string_lossy();
            text(
                &p,
                x,
                y + 78.,
                14.,
                MINT,
                false,
                format!("Đã lưu  ·  {name}"),
            );
            if link(ui, r.right() - 22., y + 78., "Tìm tệp  ›") {
                crate::diagnostics::reveal(file);
            }
        } else {
            text(
                &p,
                x,
                y + 78.,
                14.,
                SUB,
                false,
                "Ghi tự động trên PC. Xuất được cả khi điện thoại mất kết nối.",
            );
        }
        if button(
            ui,
            rect(r.right() - 207., y + 18., 185., 40.),
            "Xuất log hỗ trợ",
            true,
            self.idle(),
        ) {
            self.dispatch(Action::Report);
        }
        Frame::new()
            .fill(PANEL)
            .inner_margin(21)
            .corner_radius(14)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                if self.v.logs.is_empty() {
                    ui.label("Chưa có sự kiện.");
                }
                for l in &self.v.logs {
                    ui.label(RichText::new(l).size(14.).color(SUB));
                    ui.separator();
                }
            });
    }
    fn dialog(&mut self, ctx: &Context) {
        let Some(c) = self.confirm else { return };
        let (title,detail,action)=match c{
            Confirm::Adb=>("Dùng ADB dự phòng?", "SimLink sẽ dừng lịch đổi IP và chạy ADB đi kèm cho phiên này. Bật gỡ lỗi USB trên OPPO. Nếu máy hỏi, chỉ cho phép PC mà bạn tin cậy.".into(), Action::UseAgent(false)),
            Confirm::Clear=>("Xóa lịch sử?", "Xóa mọi bản ghi IP của điện thoại đang chọn. Tệp CSV đã xuất vẫn được giữ.".to_string(),Action::Clear),
            Confirm::Exclusive=>("Chỉ cho phép USB 4G?", "Chặn lưu lượng IPv4 và IPv6 qua các card mạng khác, gồm LAN và VPN. Kết nối từ xa có thể bị ngắt. Khi rút cáp, PC sẽ mất mạng cho đến khi chọn Mặc định hoặc đóng app.".into(),Action::Mode(Mode::Only)),
            Confirm::Air=>("Đổi IP bằng chế độ máy bay?",format!("Cả hai SIM sẽ mất sóng tạm thời. Cuộc gọi có thể bị ngắt. Mỗi lần ngắt {} giây, tối đa {} lần.",self.v.cfg.pause,self.v.cfg.tries),Action::Rotate),
            Confirm::Schedule=>("Bắt đầu lịch đổi IP?",format!("{} phút / lượt, tối đa {} lượt. {} Bạn có thể dừng lịch ở Tổng quan.",self.v.cfg.minutes,self.v.cfg.limit,if self.v.cfg.air{"Chế độ máy bay ngắt sóng cả hai SIM."}else{"Kết nối Internet sẽ gián đoạn mỗi lượt."}),Action::Auto(true)),
        };
        Modal::new(Id::new("confirm")).show(ctx, |ui| {
            ui.set_width(410.);
            ui.add_space(5.);
            ui.heading(title);
            ui.label(detail);
            ui.horizontal(|ui| {
                if ui.button("Hủy").clicked() {
                    self.confirm = None
                }
                if ui.button(RichText::new("Tiếp tục").color(MINT)).clicked() {
                    self.confirm = None;
                    self.dispatch(action)
                }
            });
        });
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.confirm = None
        }
    }
}
fn control(
    ui: &mut Ui,
    x: f32,
    y: f32,
    label: &str,
    val: &mut u32,
    range: std::ops::RangeInclusive<u32>,
    unit: &str,
) {
    text(ui.painter(), x, y, 14., SUB, false, label);
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect(x + 158., y - 15., 92., 32.))
            .id_salt(label),
    );
    child.add_sized([88., 30.], DragValue::new(val).range(range).speed(0.2));
    text(ui.painter(), x + 260., y, 14., INK, false, unit);
}
fn check(ui: &mut Ui, x: f32, y: f32, v: &mut bool, label: &str) {
    let mut sub = ui.new_child(
        UiBuilder::new()
            .max_rect(rect(x, y - 13., 750., 28.))
            .id_salt(label),
    );
    sub.checkbox(v, label);
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        while let Ok(msg) = self.client.recv.try_recv() {
            if msg.report != self.v.report {
                if let Some(file) = &msg.report {
                    crate::diagnostics::reveal(file);
                }
            }
            if self.first || msg.id != self.v.id {
                self.edit = msg.cfg.clone();
                self.first = false
            }
            if msg.busy.is_empty() {
                self.waiting = false
            }
            self.v = msg;
        }
        self.header(ctx);
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(BG)
                    .inner_margin(Margin::symmetric(26, 19)),
            )
            .show(ctx, |ui| {
                ScrollArea::vertical()
                    .id_salt(self.tab)
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.tab {
                        0 => self.dashboard(ui),
                        1 => self.device(ui),
                        2 => self.table(ui, false),
                        3 => self.settings(ui),
                        _ => self.logs(ui),
                    });
            });
        self.dialog(ctx);
        ctx.request_repaint_after(Duration::from_millis(if self.idle() { 350 } else { 100 }));
        if let Some(path) = &self.capture {
            if !self.shot
                && ((self.idle() && self.started.elapsed().as_secs() >= 3)
                    || self.started.elapsed().as_secs() > 35)
            {
                self.shot = true;
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));
            }
            {
                for event in ctx.input(|inp| inp.events.clone()) {
                    if let Event::Screenshot { image, .. } = event {
                        let bytes = image
                            .pixels
                            .iter()
                            .flat_map(|p| p.to_array())
                            .collect::<Vec<_>>();
                        let _ = image::save_buffer(
                            path,
                            &bytes,
                            image.size[0] as u32,
                            image.size[1] as u32,
                            image::ColorType::Rgba8,
                        );
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod spec;
