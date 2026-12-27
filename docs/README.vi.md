# SimLink 4G 1.1.2 (Hướng dẫn tiếng Việt)

> [English README](../README.md) · [Mục lục kỹ thuật](INDEX.md) · [Kiến trúc](ARCHITECTURE.md) · [SimLink Agent](AGENT.md) · [Xử lý sự cố](TROUBLESHOOTING.md) · [Lịch sử phiên bản](../CHANGELOG.md)

## Bản Agent cho OPPO

PC đã tin cậy dùng bộ **SimLink-Agent-Kit-1.1.2.zip** để cài ứng dụng và kích hoạt trên điện thoại. Khi cài, ColorOS có thể yêu cầu chủ máy mở khóa và chấp nhận. Chỉ mang **PC-KHAC/SimLink-PC-Private.zip** sang các PC tin cậy khác. Bản Windows 1.1.2 dùng APK 1.1.0 hiện có. Mặc định dùng Agent. Khi cần, chọn **Thiết bị → Dùng ADB dự phòng** và cấp quyền cho máy mới. Sau khi Android khởi động lại, dùng PC ban đầu kích hoạt lại Agent. Xem [hướng dẫn Agent](AGENT.md).

## Gửi báo cáo khi gặp lỗi

Chọn **Nhật ký → Xuất log hỗ trợ** hoặc chạy **Xuat-Log.cmd** cạnh `SimLink.exe` nếu không mở được giao diện. Chỉ gửi tệp `SimLink-Log-….txt` Windows vừa chọn, kèm mô tả thao tác gây lỗi. Giữ riêng khóa ghép, ZIP cá nhân, nhật ký thô và thư mục `runtime`. Xem [nhật ký chẩn đoán](DIAGNOSTICS.md).

## Bản Windows dùng ADB

Ứng dụng Windows x64 dùng điện thoại Android làm modem USB. Giao diện tiếng Việt viết bằng Rust (`eframe`/`egui`). Máy đích cần Windows 10/11 x64, trình điều khiển đồ họa hỗ trợ OpenGL và cáp truyền dữ liệu. Không cần Rust hoặc Android Studio.

## Dùng ngay

- **Bản di động** — Giải nén cả tệp ZIP vào thư mục có quyền ghi. Mở `SimLink.exe` cạnh thư mục `platform-tools`. Không chạy trực tiếp trong ZIP.
- **Bộ cài** — Chạy `SimLink-Setup-1.1.2-x64.exe`. Có thể chọn tạo biểu tượng Desktop và tự khởi động cùng tài khoản Windows. Giữ dữ liệu người dùng khi gỡ cài đặt.

1. Trên OPPO, chọn SIM dữ liệu, bật dữ liệu di động và gỡ lỗi USB. Cắm cáp và cho phép gỡ lỗi trên PC tin cậy. Lần đầu, bật **Chia sẻ kết nối USB** trong cài đặt Android. Nếu cần, cài driver ADB của hãng và driver mạng USB.
2. Mở **Thiết bị**. Kiểm tra máy được chọn là **PCHM10**. Nếu dùng máy khác, bấm **Chọn máy** ở dòng đúng. SimLink nhớ mã ADB và không tự chuyển sang điện thoại còn lại khi rút cáp. Khi đổi máy thủ công, hãy bật lại tùy chọn tự chia sẻ USB trong Cài đặt nếu cần.
3. Nếu nguồn là Wi-Fi, bấm **Chuyển sang SIM 4G**. Tác vụ này thoát chế độ máy bay, bật dữ liệu và tắt Wi-Fi của điện thoại đã chọn. Để máy tự thực hiện khi kết nối lại, bật tùy chọn tương ứng trong **Cài đặt**.
4. Trong **Tổng quan**, xem IP và dòng **Windows ưu tiên**. Chọn **Kiểm tra IP** để đo ngay hoặc bấm biểu tượng cạnh địa chỉ để sao chép. IP đo qua card USB ngay cả khi PC vẫn ưu tiên LAN.
5. Muốn các kết nối mới của PC ưu tiên SIM, đóng SimLink, bấm phải vào chương trình và chọn **Run as administrator**, sau đó chọn **Thiết bị → Ưu tiên 4G**. Kiểm tra lại dòng Windows ưu tiên và IP trong trình duyệt. Nếu Windows đã dùng USB thì bỏ qua bước này.
6. Chọn **Đổi IP 4G**. Mặc định bật chế độ máy bay **10 giây** mỗi lần, tối đa **3 lần tính cả lần đầu** cho mỗi lượt. Nếu IP trùng hoặc đã có trong lịch sử của máy, ứng dụng thử tiếp trong giới hạn này. Cả hai SIM có thể mất sóng, cuộc gọi và Internet có thể gián đoạn. Không dùng khi đang gọi. Có thể chuyển sang phương thức chỉ tắt dữ liệu trong **Cài đặt**. Khi nâng cấp, ứng dụng giữ những giá trị đã lưu trong `config.toml`.
7. **Lịch sử** cho phép lọc, sao chép IP, xuất CSV và xóa lịch sử theo từng máy. **Nhật ký** có nút mở thư mục dữ liệu.

## Chế độ mạng

| Chế độ | Tác dụng |
| --- | --- |
| Mặc định | Giữ nguyên lựa chọn đường mạng của Windows. Chỉ kết nối đo IP của SimLink được gắn với USB. |
| Ưu tiên 4G | Hạ metric IPv4 của USB trong phiên chạy. Có thể chuyển sang LAN khi 4G gián đoạn. VPN, proxy, kết nối đang mở hoặc IPv6 có thể đi đường khác. |
| Chỉ USB 4G | Thêm bộ lọc WFP tạm thời cho IPv4 và IPv6 trên card khác. Có thể mất LAN, VPN và phiên điều khiển từ xa. Chỉ bật tại PC khi đã kiểm thử. |

Hai chế độ sau cần quyền quản trị. **Chỉ USB 4G** giới hạn card mạng Windows, không khóa nguồn Internet bên trong điện thoại. Hãy tắt Wi-Fi trên điện thoại. Dòng ưu tiên là tra đường đến `1.1.1.1`. Không dùng làm bằng chứng mọi phần mềm trên PC dùng cùng địa chỉ.

Chọn **Mặc định** trước khi rút cáp để hoàn nguyên metric. Thoát ứng dụng theo cách thông thường cũng yêu cầu hoàn nguyên, với điều kiện card vẫn hiện diện. Khi rút cáp đột ngột, xem hướng dẫn khôi phục trong [TROUBLESHOOTING.md](TROUBLESHOOTING.md).

## Lịch tự động

Chỉnh khoảng cách, số lượt, số lần thử và tùy chọn bỏ qua IP từng dùng. Bấm **Lưu cài đặt**, sau đó **Tổng quan → Bật lịch**. Mốc đầu tiên tính từ lúc bật. Mỗi mốc tiếp theo tính từ lúc lượt trước kết thúc. Đóng app, đổi máy, thay đổi cấu hình hoặc đạt giới hạn sẽ dừng lịch. Ba lượt lỗi liên tiếp cũng dừng lịch. Dừng thử lại vẫn chờ kết nối hiện tại phục hồi.

Nhà mạng có thể cấp lại IP cũ hoặc dùng chung IP công khai. SimLink chỉ ghi nhận thay đổi khi hai IPv4 đo qua USB với cùng dịch vụ khác nhau. Một điện thoại phục vụ một đường mạng tại một thời điểm.

## Dữ liệu và quyền riêng tư

- Bản di động lưu trong `runtime` cạnh EXE. Bản cài lưu tại `%LOCALAPPDATA%\SimLink`. Dữ liệu gồm mã máy, cấu hình, lịch sử IP, CSV và nhật ký. Bản ZIP phát hành không kèm dữ liệu cá nhân.
- Kiểm tra qua HTTPS bằng `ipinfo.io`, dự phòng `api.ipify.org` và `checkip.amazonaws.com`. IPv6 kiểm tra qua `api6.ipify.org` nếu USB có IPv6 công khai. Các dịch vụ thấy IP kết nối, không nhận mã thiết bị. Ứng dụng tự đo khi kết nối và khoảng 3 phút một lần khi mở.
- Không chia sẻ khóa ADB. Khi chuyển PC, dùng ZIP gốc hoặc bộ cài. Chỉ chấp nhận hộp thoại ADB của máy tính tin cậy.
- Xem [hướng dẫn xử lý lỗi](TROUBLESHOOTING.md) và mục lục tài liệu bảo trì tại [docs/INDEX.md](INDEX.md).
