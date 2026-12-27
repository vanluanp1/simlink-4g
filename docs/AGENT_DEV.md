# Phát triển SimLink Agent

## Thành phần

- Windows x64 dùng Rust. src/agent.rs nhận diện agent.mode hoặc agent.key cạnh EXE và mở kết nối từ địa chỉ IPv4 của card USB đến gateway. src/engine.rs dùng giao diện điều khiển tương ứng cho cả đo IP và đổi mạng. Thiếu khóa, sai chữ ký hoặc mất Agent đều không cho phép tự chuyển sang ADB.
- Android dùng Java với minSdk 26, targetSdk 29, ưu tiên PCHM10 Android 10. MainActivity điều khiển tại chỗ. AgentService là dịch vụ có thông báo, theo dõi giao diện rndis, usb hoặc ncm và thử yêu cầu chia sẻ khi thấy cáp. Nút khởi động lại yêu cầu xác nhận tại điện thoại. Khi ColorOS từ chối, người dùng cần dùng phím nguồn.
- scripts/Activate-Agent.ps1 ghép qua ADB đã được chủ máy cho phép, kiểm tra SHA-256 APK trên máy, khởi động Bridge bằng app_process ở quyền shell và xác nhận phản hồi. Sau khi khởi động lại điện thoại hoặc tiến trình bị dừng phải kích hoạt lại. Tham khảo [hướng dẫn kích hoạt không root qua ADB](https://shizuku.rikka.app/guide/setup/) và [cấu hình USB của Android 10](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android10-release/core/java/android/hardware/usb/UsbManager.java). Dự án không cài Shizuku.
- Keys tạo hai khóa ngẫu nhiên độc lập 32 byte trong vùng riêng của APK, cấm sao lưu. Provider yêu cầu DUMP và kiểm tra UID shell khi mở tệp chỉ đọc. Khóa cục bộ nằm trên điện thoại. ZIP riêng cho PC chỉ mang khóa điều khiển USB. Các PC dùng chung quyền, thu hồi bằng cách thay khóa trên điện thoại. Giữ bí mật cả thư mục SimLink-PC và ZIP riêng.

## ADB dự phòng từ Windows 1.1.1

Mỗi phiên bản PC riêng bắt đầu với Agent. Action::UseAgent(false) chỉ chạy khi người dùng chọn ADB và xác nhận. Khi dùng ADB, ứng dụng chỉ tìm platform-tools/adb.exe cạnh EXE. Dòng thứ hai của agent.mode lưu SHA-256 của mã USB đã chuyển thành chữ thường. Mã này dùng để chọn đúng thiết bị. Android xác thực quyền ADB riêng. Giữ cách viết hoa và thường gốc khi gửi lệnh đến ADB. Lịch sử của bản ghép dùng mã chuẩn hóa chung cho hai chế độ. Không tự chuyển chế độ khi lỗi hoặc tự thử lại thao tác đang thực hiện bằng kênh khác.

Dùng Activate-Agent.ps1 -Repack trên PC đã tin cậy với đúng OPPO để cập nhật gói PC mà không khởi động lại dịch vụ. ZIP riêng có bảy tệp ở thư mục gốc gồm Xuat-Log.cmd và năm tệp platform-tools. Chỉ đóng gói các tệp cho phép. Không bao giờ sao chép khóa ADB của PC. APK 1.1.0 tương thích Windows 1.1.2.

Kiểm tra thủ công với OPPO đã cấp quyền bằng `cargo test --release --locked live::paired_fallback -- --ignored --exact --nocapture`. Đặt SIMLINK_AGENT_DIR trỏ tới thư mục giải nén trước. Thử thêm một bản sao thiếu agent.key với SIMLINK_NO_AGENT_KEY=1 để xác nhận chuyển chế độ khi Agent không kết nối được. Bài này đo IP, không ra lệnh đổi IP.

## Kênh điều khiển

Bridge chỉ lắng nghe tại loopback cổng 39661. AgentService chỉ mở cổng TCP 39662 ở địa chỉ IPv4 USB và kiểm tra địa chỉ nguồn cùng mạng con. Java và Rust xác thực hai chiều bằng HMAC-SHA256, giá trị ngẫu nhiên mới từ hai bên cho từng kết nối, mỗi kết nối một yêu cầu. Dữ liệu có xác thực toàn vẹn, không được mã hóa. Giới hạn ở cáp và máy tin cậy. Không chuyển tiếp cổng qua Internet.

Wire.allowed chỉ cho PC gửi STATUS, CALL, CELL, AIR-n hoặc DATA-n. Bridge giới hạn n từ 2 đến 30 giây, khóa thao tác đồng thời, kiểm tra trạng thái gọi trước khi ngắt mạng, cố khôi phục radio cả khi mất PC. Không nhận câu lệnh shell tùy ý. USB, USBSTATE, PING, STOP và REBOOT dành cho cục bộ. Không ghi khóa, serial hoặc IP thật vào tài liệu và bản phát hành.

## Biên dịch và phát hành

Đọc BUILD.md cho Windows. Cần JDK 17 trong .tools/android/jdk-17* hoặc JAVA_HOME, Android SDK Platform 29 với android.jar trong .tools/android/android-10 và Build Tools 34 với aapt, zipalign, lib/d8.jar và lib/apksigner.jar trong .tools/android/android-14. Dùng PowerShell tại thư mục dự án.

```powershell
. .\scripts\env.ps1
.\scripts\build-agent.ps1
.\scripts\release.ps1
.\scripts\package-agent.ps1
```

package-agent.ps1 tạo bộ kích hoạt, ZIP mã nguồn và bảng SHA-256 gồm sáu tệp. Kiểm tra nội dung ZIP trước khi phát hành.

Build APK không cần Gradle. Lần đầu sinh chứng thư ký riêng tại .tools/android, cần sao lưu an toàn simlink-release.p12 và signing.pass để cập nhật trên cùng điện thoại. Không đưa chúng vào ZIP mã nguồn hoặc bản phát hành. Không ký lại bằng khóa mới để cập nhật máy cũ. Khi cập nhật có chủ ý, dùng Activate-Agent.ps1 -Install trên PC đã xác thực. Đồng bộ phiên bản Rust, tên tệp, versionCode, versionName và giao diện Android khi phát hành.

## Kiểm thử có chọn lọc

Sau khi biên dịch APK, đặt JDK 17 trong PATH rồi chạy riêng kiểm thử Java kết nối với Rust.

```powershell
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --release --locked
cargo test --release --locked agent::tests::java_wire_compatibility -- --ignored --exact --nocapture
```

Trên bản PC đã ghép, chạy SimLink.exe --agent-check và chờ tiến trình kết thúc. Mã 0 báo Agent nhận nguồn di động, 3 báo kết nối được nhưng chưa sẵn sàng, 4 báo không kết nối được. Xác nhận riêng IP công khai qua giao diện. Thử rút cáp, gắn lại, thử PC chưa cấp ADB và kiểm tra quyền bị thu hồi. Thử nút khởi động lại bằng cách mở hộp thoại rồi hủy. Chỉ thử khởi động thật khi đã chuẩn bị PC kích hoạt lại.

Bài dưới ngắt sóng cả hai SIM. Chỉ chạy khi chủ máy đồng ý và không có cuộc gọi. Không chạy đồng loạt mọi bài ignored.

```powershell
$env:SIMLINK_AGENT_DIR = "$pwd\dist\SimLink-Agent-Kit\SimLink-PC"
cargo test --release --locked live::agent_usb -- --ignored --exact --nocapture
```

android/tests/UsbProbe.java là chương trình chẩn đoán có thời hạn cho phiên thử trực tiếp qua shell đã cấp quyền trên OPPO. Nó kiểm tra giao thức thật và logic điều khiển với tối đa một AIR-10. Nó không nằm trong APK và không kiểm tra cài đặt, provider, thông báo, vòng đời ứng dụng hay khả năng hoạt động sau khi chuyển PC. Xem PROJECT_STATUS.md để phân biệt các kết quả này.
