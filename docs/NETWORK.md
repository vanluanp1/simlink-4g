# Mạng Windows và Android

1. GetAdaptersAddresses duyệt card đang hoạt động có gateway. Đọc giá trị PnpInstanceID dưới Control/Network theo GUID. Dùng CM_Get_Parent và CM_Get_Device_IDW tìm USB composite parent. So sánh phần cuối với mã thiết bị ADB.
2. Xác minh gateway khi Android cung cấp IPv4 của rndis. Không đo khi máy chia sẻ wlan, chưa có IPv4 hoặc Android không xác nhận nguồn di động.
3. Tạo socket chỉ định IP_UNICAST_IF với chỉ mục theo thứ tự byte mạng cho IPv4 và địa chỉ nguồn USB. IPv6 dùng IPV6_UNICAST_IF theo thứ tự máy và chỉ thử khi card có IPv6 toàn cục. DNS do Windows phân giải. Kết nối HTTPS được ghim vào card, không tự chọn LAN khi lỗi.
4. ipinfo.io/json cung cấp IPv4, ASN và quốc gia. Hai dịch vụ dự phòng có thể chỉ cung cấp địa chỉ. Dùng lại cùng dịch vụ khi xác minh đổi IP. Kiểm tra lại nguồn Android, LUID và IP cục bộ để phát hiện chuyển mạng lúc đo.
5. GetBestInterface tới 1.1.1.1 minh họa tuyến IPv4 của Windows. SetIpInterfaceEntry đổi metric của card USB sang 1 và lưu trạng thái trước đó trong bộ nhớ. Chỉ hoàn nguyên khi metric chưa bị bên khác sửa.
6. Chỉ USB mở phiên WFP động, thêm bộ lọc chặn ở hai lớp outbound IP packet trong một giao dịch. Điều kiện so LUID khác với card đã chọn và loại trừ loopback. Không lưu bộ lọc vĩnh viễn. Không tự bật lại khi mở chương trình.

Hạn chế gồm chuyển nguồn bên điện thoại, IPv6 trên mạng khác khi chỉ ưu tiên IPv4, VPN và mất card khi đang thao tác. Thử trên PC cục bộ có quyền quản trị trước khi dựa vào bộ lọc. [Tùy chọn WinSock](https://learn.microsoft.com/en-us/windows/win32/winsock/ipproto-ip-socket-options) và [điều kiện WFP](https://learn.microsoft.com/en-us/windows/win32/fwp/filtering-conditions-available-at-each-filtering-layer).
