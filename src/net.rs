use crate::Result;
use socket2::{Domain, Protocol, Socket, Type};
use std::{
    ffi::CStr,
    io::{Read, Write},
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream, ToSocketAddrs},
    os::windows::io::AsRawSocket,
    ptr::{null, null_mut},
    time::Duration,
};
use windows_sys::Win32::{
    Devices::DeviceAndDriverInstallation::*, NetworkManagement::IpHelper::*,
    Networking::WinSock::*, System::Registry::*,
};

#[derive(Debug, Clone, Default)]
pub struct Adapter {
    pub idx: u32,
    pub luid: u64,
    pub name: String,
    pub serial: String,
    pub local: String,
    pub v6: String,
    pub gw: String,
    pub preferred: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Public {
    pub ip: String,
    pub v6: String,
    pub org: String,
    pub country: String,
    pub host: String,
    pub time: String,
}

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn decode(s: &[u16]) -> String {
    String::from_utf16_lossy(s.split(|v| *v == 0).next().unwrap_or_default())
}

// The composite USB parent's instance suffix is the serial reported by ADB.
unsafe fn parent_serial(guid: &str) -> String {
    let key = wide(&format!(
        r"SYSTEM\CurrentControlSet\Control\Network\{{4D36E972-E325-11CE-BFC1-08002BE10318}}\{}\Connection",
        guid
    ));
    let mut buf = [0u16; 512];
    let mut size = 1024;
    if RegGetValueW(
        HKEY_LOCAL_MACHINE,
        key.as_ptr(),
        wide("PnpInstanceID").as_ptr(),
        RRF_RT_REG_SZ,
        null_mut(),
        buf.as_mut_ptr().cast(),
        &mut size,
    ) != 0
    {
        return String::new();
    }
    let mut dev = 0;
    if CM_Locate_DevNodeW(&mut dev, buf.as_ptr(), 0) != 0 {
        return String::new();
    }
    for _ in 0..4 {
        let id = decode(&buf);
        if id.starts_with("USB\\VID_") && !id.contains("&MI_") {
            return id.rsplit('\\').next().unwrap_or("").to_string();
        }
        let mut parent = 0;
        if CM_Get_Parent(&mut parent, dev, 0) != 0
            || CM_Get_Device_IDW(parent, buf.as_mut_ptr(), 512, 0) != 0
        {
            break;
        }
        dev = parent;
    }
    String::new()
}
unsafe fn address(sa: SOCKET_ADDRESS) -> Option<IpAddr> {
    if sa.lpSockaddr.is_null() {
        return None;
    }
    match (*sa.lpSockaddr).sa_family {
        AF_INET => Some(
            Ipv4Addr::from(
                (*sa.lpSockaddr.cast::<SOCKADDR_IN>())
                    .sin_addr
                    .S_un
                    .S_addr
                    .to_ne_bytes(),
            )
            .into(),
        ),
        AF_INET6 => {
            Some(Ipv6Addr::from((*sa.lpSockaddr.cast::<SOCKADDR_IN6>()).sin6_addr.u.Byte).into())
        }
        _ => None,
    }
}
pub fn adapters() -> Vec<Adapter> {
    let mut out = vec![];
    unsafe {
        let mut n = 32768;
        let mut buf;
        loop {
            buf = vec![0u64; (n as usize).div_ceil(8)];
            let code = GetAdaptersAddresses(
                AF_UNSPEC as u32,
                GAA_FLAG_INCLUDE_GATEWAYS | GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST,
                null(),
                buf.as_mut_ptr().cast(),
                &mut n,
            );
            if code == 0 {
                break;
            }
            if code != 111 || n > 4_194_304 {
                return out;
            }
        }
        let mut best = 0;
        GetBestInterface(u32::from_ne_bytes([1, 1, 1, 1]), &mut best);
        let mut ptr = buf.as_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
        while let Some(a) = ptr.as_ref() {
            ptr = a.Next;
            if a.OperStatus != 1 || a.AdapterName.is_null() {
                continue;
            }
            let serial = parent_serial(&CStr::from_ptr(a.AdapterName.cast()).to_string_lossy());
            if serial.is_empty() {
                continue;
            }
            let idx = a.Anonymous1.Anonymous.IfIndex;
            let mut name = String::new();
            if !a.FriendlyName.is_null() {
                let mut len = 0;
                while len < 512 && *a.FriendlyName.add(len) != 0 {
                    len += 1
                }
                name = String::from_utf16_lossy(std::slice::from_raw_parts(a.FriendlyName, len));
            }
            let mut card = Adapter {
                idx,
                luid: a.Luid.Value,
                name,
                serial,
                preferred: idx == best,
                ..Default::default()
            };
            let mut u = a.FirstUnicastAddress;
            while let Some(v) = u.as_ref() {
                match address(v.Address) {
                    Some(IpAddr::V4(ip)) if !ip.is_link_local() => card.local = ip.to_string(),
                    Some(IpAddr::V6(ip)) if ip.segments()[0] & 0xe000 == 0x2000 => {
                        card.v6 = ip.to_string()
                    }
                    _ => (),
                }
                u = v.Next;
            }
            let mut g = a.FirstGatewayAddress;
            while let Some(v) = g.as_ref() {
                if let Some(IpAddr::V4(ip)) = address(v.Address) {
                    card.gw = ip.to_string()
                }
                g = v.Next;
            }
            out.push(card)
        }
    }
    out
}
pub fn for_phone(id: &str) -> Option<Adapter> {
    adapters()
        .into_iter()
        .find(|a| a.serial.eq_ignore_ascii_case(id) && !a.local.is_empty() && !a.gw.is_empty())
}
fn get(card: &Adapter, host: &str, path: &str, v6: bool) -> Result<String> {
    let local: IpAddr = if v6 { &card.v6 } else { &card.local }
        .parse()
        .map_err(|_| "USB chưa có địa chỉ mạng")?;
    let addr = (host, 443)
        .to_socket_addrs()
        .map_err(|e| e.to_string())?
        .find(|a| a.is_ipv6() == v6)
        .ok_or("Không phân giải được tên miền")?;
    let sock = Socket::new(
        if v6 { Domain::IPV6 } else { Domain::IPV4 },
        Type::STREAM,
        Some(Protocol::TCP),
    )
    .map_err(|e| e.to_string())?;
    let (level, opt, idx) = if v6 {
        (IPPROTO_IPV6, IPV6_UNICAST_IF, card.idx)
    } else {
        (IPPROTO_IP, IP_UNICAST_IF, card.idx.to_be())
    };
    unsafe {
        if setsockopt(
            sock.as_raw_socket() as usize,
            level,
            opt,
            (&idx as *const u32).cast(),
            4,
        ) != 0
        {
            return Err(format!("Không thể chọn card USB ({})", WSAGetLastError()));
        }
    }
    let t = Duration::from_secs(5);
    sock.bind(&SocketAddr::new(local, 0).into())
        .map_err(|e| e.to_string())?;
    sock.connect_timeout(&addr.into(), t)
        .map_err(|e| e.to_string())?;
    let tcp: TcpStream = sock.into();
    tcp.set_read_timeout(Some(t)).map_err(|e| e.to_string())?;
    tcp.set_write_timeout(Some(t)).map_err(|e| e.to_string())?;
    let mut conn = native_tls::TlsConnector::new()
        .map_err(|e| e.to_string())?
        .connect(host, tcp)
        .map_err(|e| e.to_string())?;
    write!(conn,"GET {path} HTTP/1.0\r\nHost: {host}\r\nConnection: close\r\nCache-Control: no-cache\r\nUser-Agent: SimLink/1.0\r\n\r\n").map_err(|e|e.to_string())?;
    let mut bytes = Vec::new();
    if let Err(e) = conn.take(32768).read_to_end(&mut bytes) {
        if bytes.is_empty() {
            return Err(e.to_string());
        }
    }
    let raw = String::from_utf8_lossy(&bytes);
    let (header, body) = raw.split_once("\r\n\r\n").ok_or("Phản hồi trống")?;
    if header.split_whitespace().nth(1) != Some("200") {
        return Err(header.lines().next().unwrap_or_default().into());
    }
    Ok(body.trim().to_owned())
}
fn decode_ip(body: &str, v6: bool) -> Result<Public> {
    let j: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
    let ip = j["ip"]
        .as_str()
        .unwrap_or(body)
        .trim()
        .parse::<IpAddr>()
        .map_err(|_| "Phản hồi IP không hợp lệ")?;
    if ip.is_ipv6() != v6 || ip.is_loopback() || ip.is_unspecified() || ip.is_multicast() {
        return Err("Sai loại IP".into());
    }
    if let IpAddr::V4(v) = ip {
        if v.is_private()
            || v.is_link_local()
            || v.is_documentation()
            || (v.octets()[0] == 100 && (64..128).contains(&v.octets()[1]))
        {
            return Err("Địa chỉ nội bộ".into());
        }
    }
    Ok(Public {
        ip: ip.to_string(),
        org: j["org"].as_str().unwrap_or("").into(),
        country: j["country"].as_str().unwrap_or("").into(),
        time: chrono::Local::now().format("%H:%M:%S").to_string(),
        ..Default::default()
    })
}
pub fn check(
    card: &Adapter,
    only: &str,
    mut report: impl FnMut(&str, Option<&str>, Duration),
) -> Result<Public> {
    let mut last = String::new();
    for (host, path) in [
        ("ipinfo.io", "/json"),
        ("api.ipify.org", "/"),
        ("checkip.amazonaws.com", "/"),
    ] {
        if !only.is_empty() && only != host {
            continue;
        }
        let started = std::time::Instant::now();
        let result = get(card, host, path, false).and_then(|s| decode_ip(&s, false));
        report(
            host,
            result.as_ref().err().map(String::as_str),
            started.elapsed(),
        );
        match result {
            Ok(mut info) => {
                info.host = host.into();
                if !card.v6.is_empty() {
                    let timer = std::time::Instant::now();
                    let ipv6 =
                        get(card, "api6.ipify.org", "/", true).and_then(|s| decode_ip(&s, true));
                    report(
                        "api6.ipify.org",
                        ipv6.as_ref().err().map(String::as_str),
                        timer.elapsed(),
                    );
                    if let Ok(p) = ipv6 {
                        info.v6 = p.ip
                    }
                }
                return Ok(info);
            }
            Err(e) => last = format!("{host} • {e}"),
        }
    }
    Err(format!("Không kiểm tra được IP qua USB. {last}"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_invalid() {
        for s in [
            "192.168.42.4",
            "100.64.0.1",
            "error",
            "::1",
            "::",
            "2001:db8::1",
        ] {
            assert!(decode_ip(s, false).is_err())
        }
    }
    #[test]
    fn response() {
        assert_eq!(
            decode_ip(r#"{"ip":"8.8.4.4","country":"US"}"#, false)
                .unwrap()
                .country,
            "US"
        );
        assert!(decode_ip("2606:4700:4700::1111", true).is_ok());
    }
}
