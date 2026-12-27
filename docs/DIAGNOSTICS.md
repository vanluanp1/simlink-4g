# Báo cáo hỗ trợ SimLink

## Khi gặp lỗi

Chọn **Nhật ký → Xuất log hỗ trợ**. Windows sẽ mở thư mục và chọn sẵn tệp SimLink-Log-….txt. Nếu giao diện treo hoặc không mở được, chạy Xuat-Log.cmd trong thư mục đã giải nén. Tệp này khởi chạy SimLink.exe với tham số --export-log --open. Chức năng xuất không cần ADB, điện thoại, mạng Internet, SQLite hay cửa sổ đồ họa đang chạy. Nếu Windows chặn thực thi chính SimLink.exe thì công cụ cũng không chạy được.

Bản di động lưu báo cáo ở runtime/Bao-cao, bản cài đặt lưu ở %LOCALAPPDATA%/SimLink/Bao-cao. Thư mục dự phòng khi không ghi được là %TEMP%/SimLink-Reports. Mỗi lần xuất tạo một tệp riêng. Người dùng tự gửi và có thể xóa tệp này khi xử lý xong. Đừng gửi kèm thư mục dữ liệu hoặc ZIP đã ghép.

Khi gửi, mô tả nút đã bấm, điều đã xảy ra và giờ gần đúng. Không cần lặp lại một thao tác gây mất sóng chỉ để thu thập thêm dữ liệu.

## Đọc báo cáo

Đầu tệp có phiên bản ứng dụng, số bản dựng Windows, tình trạng các tệp cần thiết và số card USB hoạt động khi xuất. Phần sau gồm tối đa 300 sự kiện theo thời gian cục bộ. Sự kiện ghi thao tác, kết quả, thời gian đã trôi qua tính bằng mili giây và phương thức kết nối. Dòng trạng thái chỉ xuất khi có thay đổi. Begin là lúc bắt đầu, tiếp theo thường là kết quả. Nếu chỉ còn Begin ở cuối, hãy kiểm tra thao tác đang chạy hoặc bị ngắt. Khi source=Absent, ứng dụng chưa đọc được trạng thái điện thoại, các cờ mạng khi đó không xác nhận trạng thái thực.

| Nhóm mã | Cách đọc |
| --- | --- |
| NoUsb, AdapterBind, GatewayMismatch | Kiểm tra cáp, RNDIS, card USB và gateway. USB preferred phản ánh tuyến Windows tại thời điểm đo. |
| MissingKey, InvalidKey, Pairing | Giải nén lại trọn gói đã ghép. Kiểm tra đúng bản PC và điện thoại. |
| AgentConnect, AgentReply, AgentAuth, AgentProtocol | Kiểm tra dịch vụ Agent, kết nối USB và khóa ghép. Không tự cấp quyền ADB khi lỗi. |
| Unauthorized, Offline, AdbMissing, AdbServer | Kiểm tra bộ platform-tools, quyền trên OPPO và driver của PC đang chạy ADB. |
| IpInfo, Ipify, AmazonCheckIp, IpifyV6 | Các lần kiểm tra địa chỉ công khai. Lỗi tại một nhà cung cấp có thể được khắc phục ở dịch vụ tiếp theo. IPv6 là tùy chọn. |
| Dns, Tls, HttpStatus, OsError, Timeout | Lỗi phân giải tên miền, chứng thư, HTTP, mã Windows hoặc chờ quá lâu. |
| Cycle, Restore, Compare | Ngắt và bật mạng, chờ mạng phục hồi, rồi so sánh địa chỉ. Changed là IP mới, Same là trùng IP vừa dùng, Seen là địa chỉ đã gặp. |
| Database, Startup, Crash, Failure | Kiểm tra quyền ghi, tệp dữ liệu, hỗ trợ đồ họa và thao tác gần nhất. Failure là lỗi chưa có mã riêng. |

## Bảo trì

src/diagnostics.rs dùng các trường kiểu số, cờ và giá trị liệt kê. Báo cáo được dựng lại từ các bản ghi hợp lệ trong diagnostics.previous.jsonl và diagnostics.jsonl. Mỗi tệp tối đa 512 KiB. Trạng thái quét lặp lại được gộp. Không lấy nội dung simlink.log, previous.log, tệp CSV, SQLite, cấu hình, số serial, khóa hoặc dữ liệu từ lệnh shell đưa vào báo cáo. Nhật ký cục bộ cũ vẫn có thể chứa IP và đường dẫn cá nhân. Việc xuất không truyền tệp ra ngoài.

Khi thêm mã lỗi, cập nhật Code và kiểm thử với thông báo chứa dữ liệu giả. Tránh đưa nguyên văn lỗi, URL tùy ý hoặc biến môi trường vào Entry. Chạy cargo test --release --locked diagnostics::tests và bài paired_fallback trong [tài liệu Agent](AGENT_DEV.md). Dùng SimLink.exe --export-log để thử tạo tệp không mở Explorer. Nếu thư mục không có lịch sử, tệp chỉ có thông tin hiện tại. Chỉ có dữ liệu chẩn đoán kể từ bản 1.1.2.
