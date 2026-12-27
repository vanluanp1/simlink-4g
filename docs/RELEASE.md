# Đóng gói Windows

Xem [phát hành Agent](AGENT_DEV.md) để tạo APK và bộ kích hoạt. Giữ riêng gói đã ghép, tệp agent.key, chứng thư ký và mật khẩu. Không lưu chúng vào gói nguồn.

1. Đồng bộ phiên bản trong Cargo.toml, Cargo.lock, assets/app.rc, installer/SimLink.iss, scripts/release.ps1, README và CHANGELOG. Giao diện lấy phiên bản từ Cargo.
2. Xem docs/BUILD.md. Đặt ADB và Inno Setup 6 đúng đường dẫn, đóng ứng dụng nếu đang dùng EXE trong dist.
3. Từ thư mục gốc chạy `.\scripts\release.ps1`. Có thể truyền -PlatformTools và -ISCC để đổi vị trí công cụ. Script kiểm định dạng, Clippy, test, biên dịch, thu thập thông báo thư viện Rust và tạo ZIP, Setup, SHA256SUMS.txt.
4. Đối chiếu `Get-FileHash -Algorithm SHA256` của các gói với dist/SHA256SUMS.txt. So sánh SHA-256 của EXE trong ZIP, thư mục portable và thư mục vừa cài.
5. Mở ứng dụng từ thư mục giải nén. Chạy bộ cài với thư mục thử riêng, xác minh shortcut nếu đã chọn, khởi chạy rồi gỡ bằng trình gỡ của chính bản thử.
6. Chỉ giao gói sạch. Không chuyển runtime, khóa ADB, log, serial, kết quả QA hoặc tài khoản giữa các PC.

Cờ portable.flag điều khiển vị trí ghi dữ liệu. Không thêm tệp này vào bộ cài. Dùng bộ công cụ Android kèm NOTICE và source.properties cho các PC của chủ dự án. Xem điều khoản của nhà cung cấp trước khi phân phối bên ngoài. EXE và Setup nội bộ chưa được ký bằng chứng thư nhà phát hành.
