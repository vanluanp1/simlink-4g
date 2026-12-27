# Lịch sử phiên bản

## 1.1.2

- Thêm nút Xuất log hỗ trợ trong tab Nhật ký và Xuat-Log.cmd để tạo báo cáo khi giao diện không phản hồi.
- Tự ghi sự kiện có cấu trúc về Agent, USB, ADB, kết quả đo IP, thời gian phục hồi mạng và mã lỗi. Bản TXT chỉ xuất dữ liệu chẩn đoán đã chọn. Không gửi dữ liệu tự động.

## 1.1.1

- Bản Windows ghép với APK 1.1.0 đi kèm ADB dự phòng. Agent vẫn mặc định mỗi lần mở. Trong tab Thiết bị, chủ máy có thể chủ động chuyển qua ADB và quay lại Agent.
- Gói riêng ràng buộc ADB với điện thoại đã ghép bằng SHA-256 của mã USB chuẩn hóa. Chuyển chế độ dừng lịch đổi IP, xóa kết quả cũ trên màn hình và giữ lịch sử chung của thiết bị.
- Kiểm thử bổ sung cho xác nhận qua giao diện, nhận diện điện thoại và chuyển chế độ.

## 1.1.0

- SimLink Agent cho Android 10, kích hoạt cục bộ từ PC tin cậy, có nút chia sẻ USB, kết nối lại 4G và yêu cầu khởi động lại Android.
- Gói SimLink PC riêng điều khiển qua mạng USB bằng khóa đã ghép. Khi gói ghép thiếu khóa hoặc dịch vụ chưa hoạt động, báo lỗi và không tự chuyển sang ADB.
- Thêm kiểm thử giao thức Java và Rust, chữ ký, phạm vi lệnh và quy trình thử Agent riêng trên OPPO.
- Đã kiểm thử APK trên OPPO với một lượt đổi IPv4 mới qua Agent sau 15 giây. Bộ kích hoạt đặt gói riêng trong thư mục PC-KHAC để dễ nhận biết.

## 1.0.1

- Mặc định bật chế độ máy bay trong 10 giây, tối đa 3 lần mỗi lượt và thử lại nếu IPv4 đã xuất hiện trong lịch sử.
- Thêm bài thử 10 lượt trên OPPO, ghi riêng kết quả ngay lần đầu và sau thử lại. Báo cáo dùng mã thay cho địa chỉ IP thực.
- Kiểm tra tự động cấu hình mặc định và việc giữ giá trị tùy chỉnh khi đọc tệp đã lưu.

## 1.0.0

- Màn hình tiếng Việt cho điện thoại Android dùng chung mạng USB trên Windows x64.
- Nhận diện card theo thiết bị USB gốc, xác minh nguồn Android, đo IPv4 và IPv6 khi khả dụng.
- Đổi IP bằng dữ liệu di động hoặc chế độ máy bay, thử lại có giới hạn, kiểm tra IP cũ, lịch tự dừng.
- Điều chỉnh ưu tiên IPv4 và bộ lọc giới hạn USB theo phiên cần quyền quản trị.
- Cấu hình TOML, lịch sử SQLite, xuất CSV và nhật ký cục bộ.
- Bản ZIP di động và trình cài đặt theo tài khoản Windows.
