# Trạng thái SimLink 4G 1.1.2

## Sản phẩm

Bản 1.1.2 có APK Android đã ký và bộ kích hoạt SimLink-Agent-Kit-1.1.2.zip. Chỉ mang SimLink-PC-Private.zip sang máy khác sau khi kích hoạt thành công. Setup và Portable dành cho chế độ ADB. Mã Rust trong src, mã Android trong android. Xem [hướng dẫn Agent](AGENT.md) và [tài liệu kỹ thuật](AGENT_DEV.md). EXE và Setup Windows chưa ký số.

## Kiểm thử 1.1.2

Windows 1.1.2 dùng APK 1.1.0, hỗ trợ ghi chẩn đoán và tạo tệp TXT bằng giao diện hoặc công cụ dòng lệnh. Xem [nhật ký chẩn đoán](DIAGNOSTICS.md).

- 16 kiểm thử thông thường đạt, bao gồm giới hạn tệp, gộp các lần quét lặp, ẩn dữ liệu và thao tác nút Xuất log hỗ trợ khi không kết nối. Định dạng và Clippy đạt.
- Đã kiểm tra 12 tệp trong ZIP riêng. SimLink.exe --export-log tạo báo cáo được trong bản sao có SQLite lỗi và thiếu khóa Agent. Dữ liệu thử trong nhật ký thô không xuất hiện trong báo cáo.
- Chạy riêng paired_fallback với OPPO ở cả hai tình huống có và thiếu agent.key. Báo cáo ghi được MissingKey, chuyển sang ADB dự phòng, thời gian đo IP và kết quả. Đã đối chiếu không chứa địa chỉ IP, serial, khóa hoặc đường dẫn cá nhân.
- Thử trên PC hiện tại, không ngắt sóng. Chưa thử trên PC vật lý thứ hai.

## Kiểm thử 1.1.1

- Bản Windows 1.1.1 dùng lại APK 1.1.0. Kiểm tra định dạng, Clippy và 13 bài thường đạt. Sáu bài thử chuyên biệt chạy riêng theo điều kiện.
- Giải nén lại PC-KHAC/SimLink-PC-Private.zip và đối chiếu đúng 11 tệp. Agent mặc định kết nối USB di động, ADB chỉ được chọn bằng thao tác trong mục Thiết bị. Bộ điều khiển lọc đúng OPPO đã ghép, xác nhận được IP trong cả hai chế độ, quay lại Agent và mở lại ứng dụng đều thành công.
- Bỏ agent.key trong bản sao kiểm thử, giữ agent.mode. Kiểm tra Agent báo mã 4. Không tự chuyển sang ADB. Chuyển chủ động qua ADB trên PC đã được cấp quyền đo được IP của OPPO. Chạy lại cũng bắt đầu bằng Agent.
- Kiểm thử dự phòng không ngắt mạng hay đổi IP và chưa thực hiện trên PC thứ hai. Kết quả đổi IP bên dưới thuộc phiên bản 1.1.0.

## Kiểm thử 1.1.0

| Hạng mục | Kết quả |
| --- | --- |
| Rust | 12 kiểm thử thường đạt. Định dạng và Clippy đạt. 5 bài riêng được tách khỏi lệnh thử mặc định. |
| Giao thức | Thử riêng Rust và Java thành công. Khóa sai bị từ chối. PC không được phép gửi lệnh khởi động lại. EXE kiểm tra không có khóa trả mã 4. Bộ kích hoạt từ chối chọn sai thiết bị. |
| OPPO PCHM10 | Đặt RNDIS khi mở khóa, kiểm tra Internet qua card USB và xác nhận nguồn dữ liệu di động. Thử qua phiên chẩn đoán tạm thời chạy bằng quyền shell đã được cấp. Phía Rust ở chế độ Agent không có platform-tools. |
| Đổi IP thực tế | Lượt đầu chương trình chẩn đoán hết thời gian chờ trước lần đo cuối, không kết luận được IP. Sau khi tăng thời gian chờ, lượt kế tiếp ghi nhận IP mới sau 16 giây qua VNPT. Máy bay đã tắt, dữ liệu di động đã bật lại. Đây là kiểm tra từng thành phần, không phải kết quả của APK đã cài. |
| Cài đặt | Sau lỗi -99 qua cáp, chủ máy đã cài APK trên OPPO. Đã đối chiếu SHA-256 của APK đã cài, kích hoạt qua ADB trên PC tin cậy và ghép khóa thật. Dịch vụ Android đang chạy ở chế độ foreground tại thời điểm kiểm tra. |
| Thử với APK đã cài | Giải nén gói PC riêng vào thư mục sạch, xác nhận có 6 tệp, không kèm ADB. Loại adb.exe khỏi PATH và vô hiệu hóa địa chỉ máy chủ ADB riêng cho tiến trình thử. EXE trả mã 0 trước và sau. Luồng Đổi IP trong Rust kết nối tới APK qua mạng USB, xác nhận IPv4 mới sau 15 giây trong một lần thử. Đây là kết quả một lượt trên PC ban đầu. |
| Gói mang đi | PC-KHAC/SimLink-PC-Private.zip nằm trong bộ kích hoạt cục bộ. Gói này chứa khóa riêng, được loại khỏi mọi bản phát hành chung. |
| Chưa xác minh | Độ ổn định khi chạy lâu, khởi động lại thật, tháo cáp và sử dụng PC thứ hai. Sau khi khởi động lại, bộ điều khiển cần được kích hoạt lại từ PC tin cậy. |

Kết quả 10 lượt dưới đây thuộc bản 1.0.1 dùng ADB.

## Thay đổi trong 1.0.1

Cấu hình mặc định dùng chế độ máy bay 10 giây, tối đa 3 lần kể cả lần đầu, bật thử lại với IP trùng lịch sử. Xem [báo cáo 10 lượt trên OPPO](OPPO_TEST_1.0.1.md). Các phép đo 8 giây bên dưới thuộc phiên bản trước.

- OPPO PCHM10 đạt 10/10 lượt có IPv4 mới ngay lần đầu, trung bình 18,60 giây mỗi lượt. Kiểm tra độc lập SQLite và CSV khớp nhau. Kết quả này chỉ mô tả đợt thử, không bảo đảm tỷ lệ ở các lần sau.
- Đạt 11 kiểm thử tự động, định dạng và Clippy. Bài thử 10 lượt được chạy riêng. Bản ZIP 1.0.1 giải nén vào thư mục sạch đã tạo đúng cấu hình mặc định và đo được IPv4 qua USB. Đã đối chiếu SHA-256 của EXE, ZIP và bộ cài.

## Kết quả kiểm thử 1.0.0 trên PC hiện tại

| Phần | Kết quả |
| --- | --- |
| Biên dịch | cargo fmt --check và Clippy với -D warnings đạt. 10 test tự động đạt, 2 ca yêu cầu thiết bị hoặc quyền đặc biệt được tách riêng. |
| Chọn đúng máy | OPPO PCHM10 và Samsung J7 Pro cùng kết nối. Tự chọn OPPO theo USB parent. J7 không nhận lệnh điều khiển. |
| Xác minh nguồn | OPPO ban đầu chia sẻ Wi-Fi. Sau khi chuyển sang dữ liệu di động, nguồn là rmnet_data, IP qua USB thuộc VNPT. Có cả kết nối LAN trên PC. |
| Dữ liệu di động | Thử tắt rồi bật bằng ADB và bằng luồng Rust. Lần đo Rust ngắt 8 giây, cả chu kỳ khoảng 12 giây, IP giữ nguyên và phần mềm ghi đúng Trùng IP. |
| Chế độ máy bay | Thử trên OPPO khi hai SIM không có cuộc gọi. Ngắt 8 giây, xác minh IPv4 khác sau khoảng 16 giây và mạng được khôi phục. Kết quả một lần đo không phải cam kết cho lần sau. |
| Giao diện | Đã mở 5 tab, xem ảnh kiểm tra và thử sự kiện bấm nút ở trạng thái kết nối và mất kết nối. |
| Bộ cài | Cài trong thư mục thử riêng, mở app và đo IPv4 qua USB. Thoát thành công, gỡ thành công, kiểm tra EXE thử và mục đăng ký gỡ đã biến mất. |
| ZIP | Giải nén vào đường dẫn có khoảng trắng, mở ứng dụng, xác nhận kết nối qua USB, đóng bình thường. EXE của hai bản trùng SHA-256. Không kèm runtime của máy phát triển. |

## Giới hạn cần giữ rõ

- Windows đang ưu tiên mạng khác cho tuyến IPv4 tham chiếu. Kiểm tra của SimLink đã được buộc qua card USB. Không đổi metric hoặc bật lọc mạng toàn PC trong phiên thử.
- Thử xác thực WFP bằng giao dịch hoàn tác bị Windows từ chối quyền. Cần kiểm thử thực tế **Ưu tiên 4G** và **Chỉ USB 4G** trong phiên quản trị tại PC cục bộ. Không dựa vào bộ lọc để bảo đảm không chuyển mạng trước khi xác minh.
- Thử đặt USB về chế độ sạc bằng lệnh ADB không làm trạng thái RNDIS mất đi trong lúc quan sát. Chưa kiểm chứng rút và cắm cáp vật lý, đặc biệt khi khóa máy.
- Chưa có đường IPv6 công khai trên card USB để thử đầu cuối. Chưa thử trên PC thứ hai, Windows 11 hay bản ColorOS khác.
- Đã kiểm thử logic giới hạn lịch. Chưa chạy thử kéo dài nhiều giờ hoặc mô phỏng mất điện giữa lúc bật chế độ máy bay.

## Trạng thái sau kiểm thử

Điện thoại OPPO bật dữ liệu, tắt Wi-Fi, tắt máy bay, chia sẻ USB qua mạng di động. Card USB Windows hoạt động. Không để lịch chạy ngầm. Chưa cài cố định phần mềm trên PC, có thể dùng bản di động ngay.

Khi sửa mã, ghi lại ca kiểm thử mới vào bảng trên và đối chiếu [TESTING](TESTING.md) trước khi thay đổi tuyên bố hỗ trợ.
