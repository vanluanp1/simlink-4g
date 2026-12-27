# Quyết định kỹ thuật

| Chủ đề | Lựa chọn và lý do |
| --- | --- |
| Desktop | Rust + eframe/egui và OpenGL. Không cần trình duyệt tích hợp. Font Segoe UI đọc từ Windows để hiển thị dấu tiếng Việt. |
| Xử lý | Một luồng tuần tự dùng mpsc phù hợp một modem. Hạn chế các lệnh bật và tắt radio chồng nhau. |
| IP công khai | socket2, WinSock và native-tls dùng Schannel. Chỉ định card và địa chỉ nguồn trước khi kết nối. Không đọc cấu hình proxy HTTP của hệ thống. |
| Dữ liệu | rusqlite biên dịch kèm SQLite, cấu hình TOML và tệp log có giới hạn. Không yêu cầu máy chủ. |
| Kết nối lại | Thiết bị USB được chọn theo serial, so khớp PnP bỏ phân biệt chữ hoa thường nhưng gọi adb bằng đúng chuỗi gốc. |
| Chế độ mặc định | Tôn trọng định tuyến Windows. Người dùng chủ động chọn phạm vi thay đổi toàn PC. |
| Đổi IP | Từ 1.0.1, mặc định bật chế độ máy bay 10 giây mỗi lần, tối đa 3 lần kể cả lần đầu. Bỏ qua IP đã có trong lịch sử của máy. Cấu hình tùy chỉnh vẫn được ưu tiên. |
| Phát hành | Công cụ Rust riêng tại .tools, Inno Setup theo người dùng, ZIP có cờ di động. Tách dữ liệu hoạt động khỏi bộ phát hành. |
| Agent | APK Java dùng API Android và dịch vụ có thông báo. Bộ điều khiển chạy với quyền shell do PC đã tin cậy kích hoạt, mất khi điện thoại khởi động lại. Không yêu cầu root. |
| PC đã ghép | Không phân phối khóa ADB. ZIP riêng chứa khóa điều khiển SimLink, không được phát hành công khai. Chỉ điện thoại được yêu cầu khởi động lại. |
| ADB dự phòng | Lựa chọn thủ công trong phiên, chỉ dùng cho OPPO đã ghép. Tránh yêu cầu gỡ lỗi ngoài ý muốn và tránh gửi lặp lệnh đổi IP nếu Agent vừa mất kết nối. |
