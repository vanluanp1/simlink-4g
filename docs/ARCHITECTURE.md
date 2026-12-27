# Kiến trúc SimLink

```mermaid
flowchart LR
  UI[egui] -->|Action| E[Luồng xử lý]
  E -->|View| UI
  E -->|Bản ADB hoặc dự phòng đã xác nhận| A[ADB qua USB]
  E -->|Bản ghép| G[Agent qua mạng USB]
  G --> B[Bộ điều khiển cục bộ]
  B --> P
  E --> N[WinSock + TLS]
  E --> W[IP Helper + WFP]
  E --> D[SQLite và TOML]
  A --> P[Điện thoại]
  N --> U[Card mạng USB]
  U --> P
  P --> I[Mạng di động]
```

- src/main.rs dùng mutex Local để giới hạn một phiên ứng dụng trong phiên đăng nhập, khởi tạo đường dẫn, icon và cửa sổ.
- src/ui.rs hiển thị bản sao View. Các tác vụ có thể chờ thiết bị đi qua kênh Action, không chặn vòng vẽ.
- src/engine.rs sở hữu một luồng làm việc, kết nối SQLite, Guard cho mạng và bộ hẹn giờ. recv_timeout đánh thức vòng lặp sau tối đa 6 giây để quét máy. Mỗi lần xử lý cập nhật View qua kênh ngược.
- src/adb.rs gọi tiến trình ẩn, giới hạn thời gian chờ, đọc stdout và stderr song song. src/net.rs dùng Win32 để nhận diện card rồi kiểm tra IP trực tiếp qua socket TLS. src/route.rs sở hữu phiên lọc mạng. src/store.rs lưu cấu hình và lịch sử.
- Khi đóng, Client gửi cờ hủy, gửi Exit và đợi luồng hoàn tất. Guard yêu cầu khôi phục metric khi bị hủy. Giữ vòng đời này nếu thêm chức năng chạy nền.
- src/agent.rs nhận diện chế độ đã ghép bằng agent.mode hoặc agent.key cạnh EXE. Agent dùng mạng USB đã xác thực. Khi chủ máy chọn ADB dự phòng, src/engine.rs lọc thiết bị đúng mã OPPO đã ghép trước khi gọi lệnh. Chi tiết trong [AGENT_DEV.md](AGENT_DEV.md).

Internet do Android và Windows truyền trực tiếp qua RNDIS. SimLink chỉ điều khiển và đo kết nối. Dừng SimLink không tự tắt chức năng chia sẻ USB trên điện thoại.
