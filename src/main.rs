#![windows_subsystem = "windows"]
mod adb;
mod agent;
mod diagnostics;
mod engine;
#[cfg(test)]
mod live;
mod net;
mod route;
mod store;
mod ui;
use eframe::egui;
use windows_sys::Win32::{
    Foundation::{GetLastError, ERROR_ALREADY_EXISTS},
    System::Threading::CreateMutexW,
    UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK},
};
type Result<T> = std::result::Result<T, String>;
fn main() {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(base) = exe.parent() {
            let dir = store::data_dir(base);
            if std::env::args().nth(1).as_deref() == Some("--export-log") {
                match diagnostics::export(base, &dir) {
                    Ok(file) => {
                        if std::env::args().nth(2).as_deref() == Some("--open") {
                            diagnostics::reveal(&file);
                        }
                        return;
                    }
                    Err(_) => std::process::exit(5),
                }
            }
            let previous = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                diagnostics::system(&dir, diagnostics::Step::Crash, diagnostics::Code::Panic);
                previous(info);
            }));
        }
    }
    if std::env::args().nth(1).as_deref() == Some("--agent-check") {
        let Ok(exe) = std::env::current_exe() else {
            std::process::exit(2);
        };
        let Some(base) = exe.parent() else {
            std::process::exit(2);
        };
        let code = match agent::discover(base, "") {
            Ok((_, p)) if p.ready() => 0,
            Ok(_) => 3,
            Err(_) => 4,
        };
        std::process::exit(code);
    }
    if let Err(e) = start() {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(base) = exe.parent() {
                diagnostics::system(
                    &store::data_dir(base),
                    diagnostics::Step::Startup,
                    diagnostics::Code::error(&e),
                );
            }
        }
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                net::wide(&e).as_ptr(),
                net::wide("SimLink 4G").as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
    }
}
fn start() -> Result<()> {
    unsafe {
        let handle = CreateMutexW(
            std::ptr::null(),
            0,
            net::wide(r"Local\SimLink-Desktop-v1").as_ptr(),
        );
        if handle.is_null() {
            return Err("Không thể khởi tạo cửa sổ SimLink.".into());
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return Err("SimLink đang chạy. Hãy chuyển sang cửa sổ đang mở.".into());
        }
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let base = exe
        .parent()
        .ok_or("Không tìm thấy thư mục ứng dụng.")?
        .to_path_buf();
    let dir = store::data_dir(&base);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1024., 722.])
        .with_min_inner_size([910., 595.])
        .with_title("SimLink 4G");
    if let Ok(i) = eframe::icon_data::from_png_bytes(&include_bytes!("../assets/simlink.ico")[22..])
    {
        viewport = viewport.with_icon(i)
    }
    let opt = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "SimLink 4G",
        opt,
        Box::new(move |cc| Ok(Box::new(ui::App::new(&cc.egui_ctx, base, dir)))),
    )
    .map_err(|e| e.to_string())
}
