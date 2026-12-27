# Quy trình kiểm thử

## Tự động

Nạp môi trường bằng `. .\scripts\env.ps1`. Chạy `cargo test --locked --release`. Các ca thông thường không đổi mạng. Chúng bao phủ lọc thiết bị, phân biệt Wi-Fi với di động, kiểm tra địa chỉ, phân loại IP, khóa máy được chọn, đọc card USB, SQLite, xuất CSV và cấu hình.

## OPPO thật

Với SimLink Agent, xem [quy trình thử riêng](AGENT_DEV.md). Các bước ADB bên dưới dùng cho bản Windows thông thường.

Chỉ dùng khi có đúng thiết bị thử, có thể gián đoạn Internet, không có cuộc gọi và được phép thao tác. Xem `adb devices -l` để lấy serial. Chọn phương thức bằng biến môi trường. Không lưu serial thật trong kho mã.

```powershell
$env:SIMLINK_TEST_SERIAL = 'SERIAL_CUA_MAY_THU'
$env:SIMLINK_TEST_AIR = 'no'
cargo test --release live::mobile -- --ignored --nocapture
```

Đặt SIMLINK_TEST_AIR thành yes để thử chế độ máy bay. Test dùng .tools/live-check, kiểm tra đường truyền, ghi một lần đo và một chu kỳ, so sánh kết quả với lịch sử. Nếu IP giữ nguyên, test vẫn đạt khi giao diện ghi Trùng IP. Kiểm tra trạng thái máy bay tắt và dữ liệu di động được bật sau test.

## Đo 10 lượt trên OPPO

Chỉ chạy khi được phép thực hiện 10 lượt đổi IP. Có thể ngắt sóng cả hai SIM tối đa 30 lần nếu IP liên tục trùng. Kiểm tra không có cuộc gọi, không có phiên SimLink khác, Wi-Fi trên điện thoại tắt và USB đang chia sẻ dữ liệu di động. Sau khi gán SIMLINK_TEST_SERIAL cho đúng máy, dùng lệnh riêng sau.

```powershell
cargo test --locked --release live::oppo_series -- --ignored --exact --nocapture
```

Mỗi lượt gọi cùng Action::Rotate với nút Đổi IP 4G, dùng mặc định của Settings. Cách nhau 3 giây sau khi lượt trước kết thúc. Bài thử dùng chung một lịch sử SQLite mới cho cả 10 lượt. IP ban đầu cũng được đưa vào danh sách đã gặp. Trước mỗi lượt, kiểm tra trạng thái cuộc gọi. Không tự động chạy lại cả chuỗi nếu bị ngắt giữa chừng.

Tệp rounds.csv nằm ở thư mục .tools/oppo-series-YYYYMMDD-HHMMSS. IP00 là IP ban đầu. Các IP khác được đánh số theo thứ tự gặp. Cột attempts tính cả lần thử đầu, first_success chỉ đúng khi nhận IP mới ngay lần đầu. Cột success xét kết quả sau tối đa 3 lần. duration_ms đo từ lúc gửi tác vụ đến khi xử lý xong, gồm cả đo IP và chờ mạng về. Kiểm tra đủ 10 hàng và đối chiếu SQLite trước khi báo tỷ lệ. Không đóng gói dữ liệu nhận dạng hay tệp nhật ký gốc.

## Bộ lọc

Trên máy thử cục bộ có quyền quản trị, chạy `cargo test --release route::tests::wfp_validation -- --ignored`. Test tạo và hủy giao dịch, không chủ động áp dụng bộ lọc. Kiểm thử đầu cuối riêng trong môi trường có thể mất mạng. Xác nhận lưu lượng IPv4, IPv6, DNS, LAN, VPN, loopback và khôi phục sau khi thoát.

## Hồi quy giao diện và thiết bị

- Hai Android đang cắm, một máy có SIM. Rút máy chính, kiểm tra không chuyển sang máy phụ. Cắm lại và xác nhận mạng USB có gateway.
- Giữ Wi-Fi trên Android rồi bấm kiểm tra. Đảm bảo IP Wi-Fi không được ghi như IP di động.
- Mô phỏng chưa cấp quyền, mất mạng, hết thời gian, IP cũ, dịch vụ đo trả lỗi và cáp mất khi radio đang tắt.
- Chạy lịch 1 phút với giới hạn 1, dừng lịch trước mốc, kiểm tra sau khi mở lại. Xác nhận bộ đếm và lịch sử riêng từng máy.
- Kiểm tra các tab ở 100%, 125% và 150% DPI. Xác minh copy, lọc, xuất, xóa, thông báo lỗi, trạng thái vô hiệu và cảnh báo chế độ máy bay.
- Kiểm thử bộ cài với tài khoản mới và ZIP giải nén vào đường dẫn có khoảng trắng. Đối chiếu SHA-256 và bảo đảm không có runtime trong ZIP.
