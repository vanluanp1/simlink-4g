# Bảo trì SimLink

1. Đọc README.md, docs/PROJECT_STATUS.md, docs/ARCHITECTURE.md, docs/DECISIONS.md trước khi sửa. Tìm hướng dẫn cụ thể trong docs/INDEX.md.
2. Không hard-code serial hoặc IP thật vào mã, tài liệu, test hay gói phát hành. Không ghi khóa ADB. Tất cả lệnh shell Android phải có đích rõ ràng bằng serial đúng chữ hoa, chữ thường. Không chuyển sang điện thoại khác khi mất máy đã chọn.
3. Giao diện chỉ gửi tác vụ qua kênh. Duy trì một tác vụ điều khiển SIM tại một thời điểm. Nút dừng chỉ hủy lần thử kế tiếp, luôn cố gắng khôi phục radio đang bị tắt.
4. Xác minh đường chia sẻ di động và card USB cả trước lẫn sau mỗi lần đo. So sánh cùng loại địa chỉ qua cùng nhà cung cấp. Không tự chuyển sang mạng mặc định để đo.
5. Chạy cargo fmt, cargo clippy --release --all-targets -- -D warnings, cargo test --release. Đọc docs/TESTING.md trước khi thử phần cứng. Không chạy toàn bộ test ignored một cách mù quáng.
6. Cập nhật tài liệu, CHANGELOG.md, trạng thái kiểm thử. Kiểm tra ZIP sạch và SHA-256 trước khi bàn giao. Không đóng gói thư mục runtime, .tools, target hoặc cấu hình cá nhân.
