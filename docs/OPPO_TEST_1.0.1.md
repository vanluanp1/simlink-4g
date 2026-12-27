# Thử đổi IP trên OPPO PCHM10 · SimLink 1.0.1

**10/10 lượt nhận được IPv4 mới (100%).** Trong đó 10/10 lượt thành công ngay lần thử đầu. Tổng cộng 10 lần ngắt sóng. Thời gian trung bình mỗi lượt 18.60 giây, nhanh nhất 17.45 giây, lâu nhất 20.60 giây.

## Điều kiện đo

- Ngày 2026-12-23 theo đồng hồ máy thử, từ 17:52:06 đến 17:55:41. OPPO PCHM10 dùng dữ liệu di động và chia sẻ Internet qua USB. Wi-Fi điện thoại tắt.
- Mỗi lượt là một lần gọi cùng tác vụ với nút Đổi IP 4G. Máy bay bật 10 giây mỗi lần, tối đa 3 lần trong một lượt, bật bỏ qua IP từng gặp. Chờ 3 giây giữa hai lượt.
- Dùng chung lịch sử thử nghiệm riêng cho 10 lượt. Chỉ tính thành công khi IPv4 thay đổi và chưa gặp từ đầu đợt đo, kể cả IP xuất phát. Đối chiếu kết quả trong SQLite với CSV và kiểm tra thời gian thực hiện.
- Dịch vụ đo qua card USB là ipinfo.io. IP00 là địa chỉ ban đầu. Các mã khác thay cho địa chỉ thật theo thứ tự xuất hiện. Tổng số địa chỉ khác nhau gồm cả IP xuất phát là 11.

## Dữ liệu từng lượt

| Lượt | Trước | Sau | Số lần thử | Giây | Kết quả |
| ---: | --- | --- | ---: | ---: | --- |
| 1 | IP00 | IP01 | 1 | 17.45 | Đã đổi |
| 2 | IP01 | IP02 | 1 | 18.42 | Đã đổi |
| 3 | IP02 | IP03 | 1 | 20.60 | Đã đổi |
| 4 | IP03 | IP04 | 1 | 17.59 | Đã đổi |
| 5 | IP04 | IP05 | 1 | 18.56 | Đã đổi |
| 6 | IP05 | IP06 | 1 | 19.43 | Đã đổi |
| 7 | IP06 | IP07 | 1 | 17.75 | Đã đổi |
| 8 | IP07 | IP08 | 1 | 20.10 | Đã đổi |
| 9 | IP08 | IP09 | 1 | 18.50 | Đã đổi |
| 10 | IP09 | IP10 | 1 | 17.56 | Đã đổi |

Thời gian tính từ lúc gửi tác vụ đến khi nhận kết quả, gồm đo IP, ngắt sóng và chờ kết nối trở lại. Không tính khoảng nghỉ giữa các lượt. Mẫu nhỏ trên một máy, một đường truyền và một thời điểm. Nhà mạng có thể cấp lại IP cũ ở lần khác.
