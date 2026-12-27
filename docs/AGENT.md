# SimLink Windows 1.1.2 và Agent 1.1.0 cho OPPO PCHM10

## Đã có gói riêng cho PC

Giải nén toàn bộ SimLink-PC-Private.zip vào một thư mục riêng, cắm cáp và mở SimLink.exe. Không cần chạy Setup hoặc cài lại APK. Giữ cả thư mục platform-tools để dùng khi cần.

- **Agent** là lựa chọn mặc định mỗi lần mở ứng dụng. SimLink không gọi ADB trong chế độ này.
- **ADB dự phòng** dùng khi Agent không phản hồi. Mở **Thiết bị → Dùng ADB dự phòng → Tiếp tục**. Nếu đang ưu tiên hoặc lọc mạng toàn PC, đưa về Mặc định trước. Bật gỡ lỗi USB và cho phép đúng PC tin cậy trên OPPO nếu máy hỏi. Cần driver ADB nếu Windows chưa nhận thiết bị. Chỉ OPPO đã ghép được chọn. Có thể kiểm tra và đổi IP ngay trong chế độ này.
- **Quay lại Agent** trong tab Thiết bị để dừng sử dụng ADB trong SimLink. Chuyển chế độ dừng lịch tự động. Nếu Agent mất kích hoạt sau khi khởi động lại điện thoại, kích hoạt lại trên PC ban đầu. Chuyển về Agent không thu hồi quyền gỡ lỗi đã cấp trên điện thoại.

## Khi gặp lỗi trên PC khác

1. Mở **Nhật ký → Xuất log hỗ trợ**. Không cần bật ADB, không cần có mạng và không cần đổi IP thêm.
2. Windows mở thư mục và chọn sẵn **SimLink-Log-….txt**. Nếu giao diện không mở được hoặc đang treo, chạy **Xuat-Log.cmd** cạnh SimLink.exe. Nếu cần, tìm tệp mới nhất trong thư mục runtime/Bao-cao hoặc %TEMP%/SimLink-Reports.
3. Gửi tệp TXT đó cùng giờ xảy ra lỗi, nút vừa bấm và điều bạn quan sát được. Không gửi ZIP riêng, agent.key, nhật ký thô hoặc thư mục runtime.

Báo cáo lấy tối đa 300 sự kiện gần nhất trên PC này. Ứng dụng không tự gửi dữ liệu. Chức năng có từ Windows 1.1.2 và chỉ ghi từ khi bạn sử dụng phiên bản mới.

## Cài lần đầu trên PC đã được OPPO tin cậy

1. Giải nén SimLink-Agent-Kit-1.1.2.zip vào thư mục riêng có quyền ghi. Trên PC phát triển đã có thư mục dist/SimLink-Agent-Kit.
2. Cắm cáp truyền dữ liệu, mở khóa OPPO và giữ màn hình sáng. PC này cần được phép gỡ lỗi USB. Chọn SIM dùng dữ liệu, bật dữ liệu di động và tắt Wi-Fi. Đóng phiên SimLink cũ trước khi thử.
3. Chạy **Activate-Agent.cmd**. Chọn **Cài đặt** khi ColorOS hỏi. Nếu hiện lỗi -99, mở **Quản lý tệp → Download → SimLink-Agent-1.1.0.apk** trên OPPO, cài rồi chọn **Mở**. Công cụ chờ tối đa hai phút. Nếu đã hết thời gian, chạy lại Activate-Agent.cmd sau khi cài.
4. Bật **SimLink Agent** trên OPPO. Giữ thông báo hoạt động. Nếu ColorOS thường xuyên dừng ứng dụng, cho phép ứng dụng chạy nền trong cài đặt pin. Nếu cần, bật **Chia sẻ kết nối USB**. Đợi điện thoại báo **Sẵn sàng qua USB**.
5. Kiểm tra cửa sổ kích hoạt. Dòng “Verified” xác nhận PC kết nối được Agent và thấy dữ liệu di động. Nếu có cảnh báo, kiểm tra mạng USB và chạy lại sau khi sửa. Việc tạo ZIP riêng chưa đủ để xác nhận kết nối.

Chỉ kích hoạt khi điện thoại không có cuộc gọi và không thực hiện đổi IP. Bộ kích hoạt chọn đúng một OPPO PCHM10 đã cấp quyền, kiểm tra APK và đặt mặc định chia sẻ RNDIS khi mở khóa. Không cần root. Không chuyển khóa gỡ lỗi USB sang máy khác.

## Dùng trên PC khác

1. Mở thư mục **PC-KHAC** cạnh Activate-Agent.cmd. Chỉ chép **SimLink-PC-Private.zip** sang Windows 10/11 x64 mà bạn tin cậy. Giải nén toàn bộ vào một thư mục riêng rồi chạy **SimLink.exe**. Giữ agent.key và agent.mode cạnh EXE. Không cần bộ Setup hoặc Portable ADB.
2. Cắm OPPO, đợi Windows nhận card mạng USB. Khi đang dùng Agent, nếu công cụ khác trên PC yêu cầu gỡ lỗi, bạn có thể từ chối. ColorOS có thể yêu cầu mở khóa, chọn chức năng USB hoặc bật chia sẻ trong cài đặt. Nếu thiếu driver mạng USB/RNDIS, kiểm tra Windows Update và Trình quản lý thiết bị.
3. Xem nguồn mạng và **Kiểm tra IP**. Khi máy có cả LAN hoặc Wi-Fi, Windows có thể ưu tiên chúng. Để đưa các ứng dụng khác qua OPPO, kiểm tra định tuyến trong tab Thiết bị và tùy chọn ưu tiên 4G. Thay đổi toàn hệ thống có thể yêu cầu quyền quản trị.
4. Chọn **Đổi IP** khi bạn có thể ngắt mạng. Mặc định bật chế độ máy bay 10 giây, tối đa ba lượt, có kiểm tra trùng IP. Cả hai SIM mất sóng tạm thời. Nhà mạng có thể cấp lại địa chỉ cũ. Kiểm tra kết quả trên PC trước khi tiếp tục.

Chia sẻ mạng có thể phát sinh chi phí dữ liệu. Mạng RNDIS cấp Internet cho máy được cắm cáp, còn khóa ghép dùng để điều khiển Agent. Chỉ cắm cáp vào PC tin cậy. Không đăng ZIP riêng hoặc agent.key lên mạng. Khi mất gói, chọn **Thu hồi quyền tất cả PC** trên OPPO, bật lại Agent và chạy lại bộ kích hoạt để tạo gói mới. Thay gói trên mọi máy được phép.

## Cắm cáp mà không nhận

1. Mở khóa OPPO, kiểm tra cáp có truyền dữ liệu, thử cổng khác và mở SimLink Agent. Chọn **Khôi phục chia sẻ USB**. Nếu cần, bật chia sẻ USB trong cài đặt Android. Nút **Kết nối lại 4G** dùng khi PC đã nhận card nhưng mạng di động không hoạt động ổn định.
2. Khi bộ điều khiển còn chạy, nút **Khởi động lại Android** hoạt động cục bộ, kể cả khi PC chưa nhận USB. Lưu công việc, bấm nút và xác nhận. Đây là yêu cầu khởi động lại bình thường, không xóa dữ liệu. Nếu ColorOS chặn lệnh hoặc bộ điều khiển đã dừng, dùng nút nguồn của điện thoại.
3. **Sau khi khởi động lại Android**, mở khóa, nối với PC ban đầu và chạy lại Activate-Agent.cmd. Bộ điều khiển không root chỉ tồn tại trong phiên Android hiện tại. Giữ gói PC cũ nếu chưa thu hồi khóa, xóa dữ liệu hoặc gỡ ứng dụng. Nếu ColorOS dừng bộ điều khiển, cũng cần kích hoạt lại.

## Dừng sử dụng

**Tạm dừng Agent** ngừng nhận lệnh từ PC. Để dừng cả bộ điều khiển, chạy `powershell.exe -NoProfile -File .\Activate-Agent.ps1 -Stop` trên PC ban đầu với đúng OPPO đã kết nối. Muốn bỏ chia sẻ USB mặc định, chọn lại chế độ sạc trong phần cấu hình USB mặc định của tùy chọn nhà phát triển và tắt chia sẻ USB. Có thể gỡ ứng dụng Android và xóa gói riêng khi không dùng nữa.
