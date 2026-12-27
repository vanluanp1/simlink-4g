# Lưu trữ cục bộ

| Tệp | Vai trò |
| --- | --- |
| config.toml | serial, pause, tries, air, minutes, limit, skip_seen, auto_usb, auto_cell. Giới hạn đầu vào lúc đọc. Ghi tệp tạm trước khi đổi tên. |
| history.sqlite | Bảng history với id, serial, ts theo giờ máy, old, new, elapsed tính bằng giây, result, method, detail. Chỉ mục by_device theo serial và id. |
| simlink.log | Nhật ký cục bộ có thể chứa IP và đường dẫn. Khi vượt khoảng 1 MB, luân chuyển sang previous.log. Không gửi tệp này. |
| diagnostics.jsonl, diagnostics.previous.jsonl | Sự kiện chẩn đoán có cấu trúc, tối đa 512 KiB mỗi tệp. |
| Bao-cao/SimLink-Log-*.txt | Báo cáo thủ công, không chứa nhật ký thô. Xem [DIAGNOSTICS](DIAGNOSTICS.md). |
| SimLink-*.csv | Toàn bộ lịch sử máy đang chọn, UTF-8 BOM, trích dẫn cột và bảo vệ ô có tiền tố công thức. |

Thống kê đếm các lần thử thay vì lượt lịch. Đã đổi và Đã dùng là thay đổi so với lần ngay trước. IP khác nhau tính cả địa chỉ đo lần đầu. Màn hình chỉ tải 500 hàng gần nhất. Xóa trong ứng dụng chỉ xóa hàng SQLite của thiết bị đang chọn. CSV và log độc lập.

Dữ liệu không mã hóa riêng. Đóng ứng dụng trước khi sao lưu. Khi đổi lược đồ, sao lưu tệp, thêm migration giao dịch có user_version, kiểm thử nâng cấp và phục hồi.
