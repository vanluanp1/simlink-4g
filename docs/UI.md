# Giao diện

Màn hình chính có thanh điều hướng, vùng cuộn, thanh trạng thái và hộp thoại xác nhận. src/ui.rs đặt màu nền tối, font Segoe UI và bộ điều khiển chung. Cỡ mở 1024 × 722 theo điểm logic. Tối thiểu 910 × 595, nội dung dài có thể cuộn.

| Tab | Thao tác và trạng thái |
| --- | --- |
| Tổng quan | Xem và sao chép IPv4, kiểm tra IP, đổi IP, xem ưu tiên tuyến, bật và tắt lịch, 3 bản ghi gần nhất. |
| Thiết bị | Chọn theo serial, xem SIM, pin và USB, chuyển sang SIM, yêu cầu RNDIS, chọn chế độ Windows. |
| Lịch sử | Lọc trong tối đa 500 bản ghi gần nhất, sao chép địa chỉ, xuất tất cả và xóa theo máy. |
| Cài đặt | Chọn phương thức, kéo hoặc nhập số, lưu thay đổi, đặt điều kiện khi cắm lại. |
| Nhật ký | Xem sự kiện, mở thư mục dữ liệu. |

Với bản QA riêng, chạy `cargo build --release --features qa`. Gán SIMLINK_QA_SCREEN là đường dẫn PNG trong thư mục thử và SIMLINK_QA_TAB từ 0 đến 4, sau đó chạy EXE thử. Ứng dụng lưu một ảnh từ chính bộ đệm hiển thị rồi thoát. Ảnh có thể chứa IP và mã máy. Không đưa ảnh đó vào bản phát hành. Biên dịch lại không có tính năng qa trước khi đóng gói.
