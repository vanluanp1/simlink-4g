use crate::{
    adb,
    net::{self, Adapter},
    Result,
};
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use socket2::{Domain, Protocol, Socket, Type};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpStream},
    path::Path,
    time::Duration,
};

type Auth = Hmac<Sha256>;
fn signature(key: &[u8], msg: &str) -> Auth {
    let mut h = Auth::new_from_slice(key).expect("HMAC key size");
    h.update(msg.as_bytes());
    h
}
fn receive(sock: &mut TcpStream, limit: u64) -> Result<String> {
    let mut frame = String::new();
    BufReader::new(sock.take(limit))
        .read_line(&mut frame)
        .map_err(|_| "Agent không trả lời.")?;
    if !frame.ends_with('\n') || !frame.is_ascii() {
        return Err("Phản hồi Agent không hợp lệ.".into());
    }
    frame.pop();
    Ok(frame)
}
fn verify(key: &[u8], ctx: &str, line: &str) -> Result<String> {
    let (body, sig) = line.split_once(' ').ok_or("Thiếu chữ ký Agent.")?;
    let tag = hex::decode(sig).map_err(|_| "Chữ ký Agent không hợp lệ.")?;
    signature(key, &format!("R:{ctx}:{body}"))
        .verify_slice(&tag)
        .map_err(|_| "Không xác minh được phản hồi của điện thoại.")?;
    let result = String::from_utf8(hex::decode(body).map_err(|_| "Lỗi dữ liệu Agent.")?)
        .map_err(|_| "Lỗi văn bản Agent.")?;
    match result.as_str() {
        "ERR CALL" => Err("Có cuộc gọi hoặc không đọc được trạng thái SIM.".into()),
        "ERR BUSY" => Err("Agent đang xử lý tác vụ khác.".into()),
        "ERR NETWORK" => Err("Bật dữ liệu SIM, tắt Wi-Fi và chế độ máy bay trước khi đổi.".into()),
        s if s.starts_with("ERR ") => Err(format!("Agent từ chối lệnh ({s}).")),
        _ => Ok(result),
    }
}
pub fn mode(base: &Path) -> bool {
    base.join("agent.key").exists() || base.join("agent.mode").exists()
}
// Bind the optional ADB fallback to the phone used to create this private kit.
pub fn usb_pin(base: &Path) -> Result<[u8; 32]> {
    let invalid = || "Gói PC chưa có mã nhận diện OPPO. Hãy chạy lại Activate-Agent.".to_owned();
    let marker = std::fs::read_to_string(base.join("agent.mode")).map_err(|_| invalid())?;
    let mut lines = marker.lines();
    if lines.next() != Some("SimLink USB") {
        return Err(invalid());
    }
    let mut pin = [0; 32];
    hex::decode_to_slice(lines.next().ok_or_else(invalid)?, &mut pin).map_err(|_| invalid())?;
    Ok(pin)
}
pub fn usb_matches(pin: &[u8; 32], serial: &str) -> bool {
    adb::valid(serial) && Sha256::digest(serial.to_ascii_lowercase()).as_slice() == pin
}
pub fn request(base: &Path, card: &Adapter, op: &str) -> Result<String> {
    let raw = std::fs::read_to_string(base.join("agent.key"))
        .map_err(|_| "Thiếu agent.key. Dùng gói PC đã ghép với OPPO.")?;
    let key = hex::decode(raw.trim()).map_err(|_| "Khóa Agent không hợp lệ.")?;
    if key.len() != 32 {
        return Err("Cần ghép lại SimLink Agent.".into());
    }
    let ip = card
        .gw
        .parse::<Ipv4Addr>()
        .map_err(|_| "Không có gateway USB.")?;
    let local = card
        .local
        .parse::<Ipv4Addr>()
        .map_err(|_| "Không có IPv4 USB.")?;
    if !ip.is_private() || !local.is_private() {
        return Err("Không phải mạng USB riêng.".into());
    }
    let socket =
        Socket::new(Domain::IPV4, Type::STREAM, Some(Protocol::TCP)).map_err(|e| e.to_string())?;
    socket
        .bind(&SocketAddr::from((local, 0)).into())
        .map_err(|_| "Không thể dùng địa chỉ USB.")?;
    socket
        .connect_timeout(
            &SocketAddr::from((ip, 39662)).into(),
            Duration::from_millis(1800),
        )
        .map_err(|_| "Chưa kết nối Agent. Kiểm tra ứng dụng trên OPPO.")?;
    exchange(socket.into(), &key, op)
}
fn exchange(mut sock: TcpStream, key: &[u8], op: &str) -> Result<String> {
    sock.set_read_timeout(Some(Duration::from_secs(3)))
        .map_err(|e| e.to_string())?;
    sock.set_write_timeout(Some(Duration::from_secs(3)))
        .map_err(|e| e.to_string())?;
    let hello = receive(&mut sock, 64)?;
    let nonce = hello
        .strip_prefix("SL1 ")
        .filter(|s| s.len() == 32 && s.bytes().all(|c| c.is_ascii_hexdigit()))
        .ok_or("Không đúng giao thức Agent.")?;
    let mut bytes = [0; 16];
    getrandom::getrandom(&mut bytes).map_err(|_| "Không tạo được mã phiên.")?;
    let client = hex::encode(bytes);
    let ctx = format!("{nonce}:{client}:{op}");
    let sig = hex::encode(signature(key, &format!("Q:{ctx}")).finalize().into_bytes());
    writeln!(sock, "{client} {op} {sig}").map_err(|_| "Lỗi gửi lệnh USB.")?;
    sock.set_read_timeout(Some(Duration::from_secs(
        if op.starts_with("AIR-") || op.starts_with("DATA-") {
            60
        } else {
            14
        },
    )))
    .map_err(|e| e.to_string())?;
    let line = receive(&mut sock, 65536)
        .map_err(|_| "Agent chưa trả lời. Kiểm tra khóa ghép và mạng USB.")?;
    verify(key, &ctx, &line)
}
pub fn status(base: &Path, card: &Adapter) -> Result<adb::Phone> {
    let p = adb::parse(&request(base, card, "STATUS")?)?;
    if p.gateway != card.gw {
        return Err("Gateway điện thoại và Windows khác nhau.".into());
    }
    Ok(p)
}
pub fn discover(base: &Path, id: &str) -> Result<(Adapter, adb::Phone)> {
    let mut err = "Chờ mạng USB. Mở SimLink Agent và chọn Khôi phục chia sẻ USB.".to_string();
    for card in net::adapters().into_iter().filter(|a| {
        !a.gw.is_empty()
            && !a.local.is_empty()
            && (id.is_empty() || a.serial.eq_ignore_ascii_case(id))
    }) {
        match status(base, &card) {
            Ok(p) => return Ok((card, p)),
            Err(e) => err = e,
        }
    }
    Err(err)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires Java 17 and Android sources, no device needed"]
    fn java_wire_compatibility() {
        use std::io::BufReader;
        use std::process::{Command, Stdio};
        let mut proc = Command::new("java")
            .args(["-cp", "android/out/classes", "android/tests/WireTest.java"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = BufReader::new(proc.stdout.take().unwrap());
        let mut port = String::new();
        input.read_line(&mut port).unwrap();
        let open =
            || TcpStream::connect(("127.0.0.1", port.trim().parse::<u16>().unwrap())).unwrap();
        assert_eq!(exchange(open(), &[0x35; 32], "STATUS").unwrap(), "OK");
        assert!(exchange(open(), &[0x42; 32], "AIR-10").is_err());
        assert!(exchange(open(), &[0x35; 32], "REBOOT").is_err());
        assert!(proc.wait().unwrap().success());
    }
    #[test]
    fn signed_reply_is_bound_to_current_request() {
        let k = [4; 32];
        let body = hex::encode("OK");
        let sign = hex::encode(
            signature(&k, &format!("R:request:{body}"))
                .finalize()
                .into_bytes(),
        );
        let frame = format!("{body} {sign}");
        assert_eq!(verify(&k, "request", &frame).unwrap(), "OK");
        assert!(verify(&k, "other", &frame).is_err());
        assert!(verify(&[1; 32], "request", &frame).is_err());
        assert!(verify(&k, "request", &format!("00 {sign}")).is_err());
    }
}
