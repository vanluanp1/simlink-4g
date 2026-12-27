# Biên dịch trên Windows x64

Yêu cầu PowerShell, Rust stable với host x86_64-pc-windows-gnu, rustfmt, clippy, MinGW-w64 có dlltool, as và windres. Dự án đã thử với Rust 1.100.1 và w64devkit 2.12.1. Dùng Cargo.lock để tái tạo phiên bản thư viện.

Với bản nguồn trên PC hiện tại, chạy từ thư mục dự án.

```powershell
. .\scripts\env.ps1
cargo fmt --check
cargo clippy --locked --release --all-targets -- -D warnings
cargo test --locked --release
cargo build --locked --release
```

Mở target/release/simlink.exe trong phiên shell trên. Với bản dùng hằng ngày nên mở dist/SimLink-Portable/SimLink.exe để tìm ADB bên cạnh.

## Chuyển bộ nguồn sang máy phát triển mới

1. Cài [Rust](https://rustup.rs) với toolchain stable-x86_64-pc-windows-gnu. Thêm rustfmt, clippy. Kiểm tra rustc -vV để xác nhận host.
2. Giải nén [w64devkit](https://github.com/skeeto/w64devkit/releases) vào .tools/w64devkit hoặc thêm thư mục bin tương ứng vào PATH. Giữ icon đã có trong assets. scripts/icon.ps1 tạo lại icon bằng System.Drawing nếu cần.
3. Đặt [Platform Tools](https://developer.android.com/tools/releases/platform-tools) tại .tools/platform-tools và [Inno Setup 6](https://jrsoftware.org/inno-setup/downloads) tại .tools/inno để kiểm thử và đóng gói.
4. Chạy các lệnh ở trên. Lần đầu cần tải thư viện từ crates.io. Không chép .tools/cargo hoặc target từ máy cũ vào bản phát hành.

## Sự cố biên dịch

- dlltool không tìm thấy as hoặc báo CreateProcess — kiểm tra thư mục w64devkit/bin nằm trước bin/self-contained trong PATH. Dùng Get-Command dlltool.exe,as.exe,windres.exe.
- Không tìm thấy libgcc_eh — scripts/env.ps1 ưu tiên trình liên kết x86_64-w64-mingw32-gcc.exe và thư viện self-contained trong sysroot của Rust. Xác nhận rustc --print sysroot.
- File đang dùng — đóng đúng phiên SimLink trước khi ghi đè EXE, không dừng tiến trình ADB của phần mềm khác.
