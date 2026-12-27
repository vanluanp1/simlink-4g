# Xử lý sự cố SimLink

| Hiện tượng | Cách kiểm tra và phục hồi |
| --- | --- |
| Thiết bị trống | Kiểm tra cáp dữ liệu, bật USB debugging, mở khóa Android và cấp quyền cho PC mới. Bấm Quét lại USB. |
| ADB bị từ chối | Kiểm tra hộp thoại khóa RSA trên đúng điện thoại. Nếu cần thu hồi quyền USB debugging trong tùy chọn nhà phát triển, lưu ý thao tác đó thu hồi các máy đã tin cậy. |
| Không có ADB | Giữ đúng thư mục platform-tools đi kèm EXE. Nếu tệp bị thiếu, giải nén lại ZIP hoặc lấy Android Platform Tools từ Google. |
| Chưa có mạng USB | Bật Chia sẻ kết nối USB trong cài đặt điện thoại. Kiểm tra Device Manager có card Remote NDIS và giao diện Android ADB. Cài đúng driver OEM của máy. Một số ROM cần bật chia sẻ thủ công sau mỗi lần cắm cáp. |
| Có Internet nhưng không đo được IP | Xem nguồn chia sẻ. Nếu wlan0, Android đang dùng Wi-Fi. Chọn Chuyển sang SIM 4G. Nếu VPN hoặc DNS chặn các dịch vụ đo IP, tạm dừng tác vụ và kiểm tra chính sách mạng. Không đổi IP nếu nguồn chưa rõ. |
| Trình duyệt báo IP khác | PC có thể ưu tiên LAN, proxy, VPN hay IPv6. Mở lại ứng dụng bằng Run as administrator và thử Ưu tiên 4G. Đóng phiên trình duyệt cũ rồi kiểm tra lại. |
| IP giữ nguyên | Kết nối di động mới có thể được cấp lại IP trước. Thử chế độ máy bay khi không có cuộc gọi. Không có bảo đảm sẽ nhận được IP mới. |
| Điện thoại bị rút khi đang đổi | Mở khóa máy. Kiểm tra chế độ máy bay đã tắt, dữ liệu di động và chia sẻ USB đã bật. Cắm lại cáp, chọn cùng thiết bị và đo lại. |
| PC mất mạng sau khi chọn Chỉ USB | Chọn Mặc định hoặc đóng SimLink. Chờ ứng dụng kết thúc. Bộ lọc thuộc phiên WFP sẽ bị gỡ. Cắm lại đúng cổng USB nếu card đã biến mất. |
| Ưu tiên USB còn hiệu lực sau khi sự cố | Mở ncpa.cpl, tìm đúng card USB → Properties → IPv4 → Properties → Advanced. Bật lại Automatic metric nếu trước đây dùng tự động, hoặc nhập lại metric trước đó. Không sửa card LAN khác. |
| Cửa sổ không mở | Kiểm tra chỉ một phiên SimLink, driver OpenGL, quyền ghi thư mục và đủ dung lượng. Bản di động nên giải nén ở thư mục người dùng. |

Để báo lỗi, sao chép phiên bản Windows, model, Android, tình trạng ADB, nguồn mạng và bước gặp lỗi. Xóa mã điện thoại, IP và đường dẫn cá nhân khỏi nội dung chia sẻ. [Tài liệu ADB](https://developer.android.com/tools/adb) · [Driver OEM](https://developer.android.com/studio/run/oem-usb) · [Platform Tools](https://developer.android.com/tools/releases/platform-tools).
