# Điều khiển ADB

Ưu tiên `platform-tools/adb.exe` cạnh ứng dụng, sau đó thư mục tools/adb, cấu hình Android SDK và PATH. Không chạy kill-server toàn cục. Máy đích cần driver và xác nhận khóa RSA lần đầu.

| Tác vụ | Lệnh phía Android |
| --- | --- |
| Danh sách | adb devices -l trên PC |
| Thông tin máy | getprop ro.product.brand, ro.product.model, ro.build.version.release và ro.build.version.opporom |
| Trạng thái | settings get global mobile_data, airplane_mode_on, wifi_on và getprop sys.usb.config |
| Nguồn chia sẻ | dumpsys connectivity, tìm Current upstream. Ghép địa chỉ rndis từ ip -o -4 addr show với gateway của Windows. |
| Kiểm tra cuộc gọi | dumpsys telephony.registry, lọc mCallState. Bỏ qua chu kỳ máy bay nếu đọc được trạng thái đổ chuông hoặc đang gọi. |
| Dữ liệu | svc data disable và svc data enable |
| Máy bay | cmd connectivity airplane-mode enable và disable |
| Chuyển sang SIM | Tắt máy bay, bật dữ liệu và gọi svc wifi disable |
| USB | svc usb setFunctions rndis |

Lệnh điều khiển dùng `adb -s SERIAL shell`. Giá trị serial đi qua đối số tiến trình. Loại bỏ đích mạng và giả lập trong danh sách chọn. Chỉ tự chọn khi có đúng một điện thoại đã cấp quyền trùng thiết bị USB gốc. Nếu máy cũ bị rút, giữ lựa chọn. Thay đổi lựa chọn thủ công sẽ dừng lịch.

Không dùng quyền root. Lệnh RNDIS có thể chỉ đổi USB function. ROM có thể yêu cầu người dùng bật chia sẻ mạng trong cài đặt.
