# Chu kỳ đổi IP

Mặc định từ 1.0.1 dùng chế độ máy bay trong 10 giây, tối đa 3 lần mỗi lượt và bật kiểm tra IP trong lịch sử. Một lượt tương ứng một lần nhấn Đổi IP 4G. Chỉ cần một lần nhận IP mới là lượt đó kết thúc. Tỷ lệ thay đổi trên giao diện tính theo từng lần ngắt và kết nối lại. Khi đánh giá theo lượt và yêu cầu IP chưa dùng, chỉ tính kết quả Đã đổi.

1. Làm mới thiết bị, xác minh nguồn di động và đo IPv4 trước. Dừng nếu không xác định được nguồn.
2. Nếu dùng chế độ máy bay, kiểm tra trạng thái cuộc gọi mà ROM cung cấp. Không xem bước này là bảo đảm phát hiện mọi cuộc gọi, nhất là cuộc gọi qua ứng dụng.
3. Một script shell trên Android đăng ký trap khôi phục rồi ngắt, chờ 2–30 giây và bật lại. Nếu tiến trình thất bại, thử gửi lệnh khôi phục riêng. Cáp hoặc phần cứng lỗi vẫn có thể cần khôi phục bằng tay.
4. Làm mới khoảng 1,3 giây một lần, kiểm tra lại radio và chia sẻ sau khoảng 7 giây nếu chưa phục hồi. Ngân sách chờ khoảng 50 giây cộng thời gian lệnh đang chạy.
5. Đo qua cùng dịch vụ. Nếu giống IP ngay trước, ghi Trùng IP. Nếu khác và từng có trong lịch sử, ghi Đã dùng. Nếu khác và mới, ghi Đã đổi. Lỗi đo không tính thành công.
6. Chờ 3 giây giữa các lần thử. Tối đa 1–5 lần mỗi lượt. Yêu cầu dừng vẫn hoàn thành phần bật lại dữ liệu.
7. Lịch chạy trong bộ nhớ, từ 1–1440 phút và 1–1000 lượt. Mỗi lượt thất bại nếu không đạt yêu cầu, có lỗi hoặc mất thiết bị. Dừng sau 3 lỗi liên tiếp. Không tiếp tục lịch cũ khi mở lại app.

Không có API yêu cầu nhà mạng cấp một địa chỉ cụ thể. Kiểm tra IPv4 theo từng kết nối chỉ chứng minh địa chỉ dịch vụ đó quan sát được.
