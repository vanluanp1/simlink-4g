use crate::Result;
use std::{
    io::Read,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Debug, Default)]
pub struct Device {
    pub serial: String,
    pub model: String,
    pub state: String,
}
#[derive(Clone, Debug, Default)]
pub struct Phone {
    pub brand: String,
    pub model: String,
    pub android: String,
    pub os: String,
    pub operators: String,
    pub radio: String,
    pub battery: String,
    pub temp: String,
    pub data: bool,
    pub airplane: bool,
    pub wifi: bool,
    pub source: String,
    pub tether: bool,
    pub gateway: String,
}
impl Phone {
    pub fn cell(&self) -> bool {
        cellular(&self.source)
    }
    pub fn ready(&self) -> bool {
        self.data && self.cell() && self.tether && !self.airplane
    }
}
pub fn cellular(s: &str) -> bool {
    [
        "rmnet",
        "ccmni",
        "pdp",
        "wwan",
        "v4-rmnet",
        "v4-ccmni",
        "usb_rmnet",
        "r_rmnet",
        "seth",
    ]
    .iter()
    .any(|p| s.starts_with(p))
}
pub fn find(base: &Path) -> Option<PathBuf> {
    let mut paths = vec![
        base.join("platform-tools/adb.exe"),
        base.join("tools/adb/adb.exe"),
    ];
    for var in ["LOCALAPPDATA", "ANDROID_HOME", "ANDROID_SDK_ROOT"] {
        if let Some(home) = std::env::var_os(var) {
            let p = PathBuf::from(home);
            if var == "LOCALAPPDATA" {
                paths.extend([
                    p.join("SimLink/platform-tools/adb.exe"),
                    p.join("Android/Sdk/platform-tools/adb.exe"),
                ]);
            } else {
                paths.push(p.join("platform-tools/adb.exe"));
            }
        }
    }
    if let Some(path) = std::env::var_os("PATH") {
        paths.extend(
            std::env::split_paths(&path)
                .filter(|p| p.is_absolute())
                .map(|p| p.join("adb.exe")),
        );
    }
    paths.into_iter().find(|p| p.is_file())
}
pub fn run(mut cmd: Command, secs: u64) -> Result<String> {
    let mut child = cmd
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut out = child.stdout.take().unwrap();
    let mut err = child.stderr.take().unwrap();
    let read = thread::spawn(move || {
        let mut s = Vec::new();
        let _ = out.read_to_end(&mut s);
        s
    });
    let re = thread::spawn(move || {
        let mut s = Vec::new();
        let _ = err.read_to_end(&mut s);
        s
    });
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break status;
        }
        if start.elapsed().as_secs() >= secs {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Quá thời gian chờ lệnh".into());
        }
        thread::sleep(Duration::from_millis(35));
    };
    let stdout = String::from_utf8_lossy(&read.join().unwrap_or_default()).replace('\r', "");
    let stderr = String::from_utf8_lossy(&re.join().unwrap_or_default())
        .trim()
        .to_string();
    if !status.success()
        || stdout.contains("SecurityException")
        || stderr.contains("SecurityException")
    {
        return Err(format!("{} {}", stderr, stdout)
            .trim()
            .chars()
            .take(260)
            .collect());
    }
    Ok(stdout)
}
pub fn list(adb: &Path) -> Result<Vec<Device>> {
    let mut cmd = Command::new(adb);
    cmd.args(["devices", "-l"]);
    Ok(parse_list(&run(cmd, 10)?))
}
fn parse_list(s: &str) -> Vec<Device> {
    s.lines()
        .filter_map(|line| {
            let mut p = line.split_whitespace();
            let id = p.next()?;
            let state = p.next()?;
            if !matches!(state, "device" | "unauthorized" | "offline") || !valid(id) {
                return None;
            }
            let model = p
                .find_map(|x| x.strip_prefix("model:"))
                .unwrap_or("Android")
                .replace('_', " ");
            Some(Device {
                serial: id.into(),
                model,
                state: state.into(),
            })
        })
        .collect()
}
pub fn valid(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 120
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_' || c == b'.')
        && !id.starts_with("emulator-")
}
pub fn shell(adb: &Path, id: &str, script: &str) -> Result<String> {
    if !valid(id) {
        return Err("Chưa chọn đúng thiết bị USB".into());
    }
    let mut cmd = Command::new(adb);
    cmd.args(["-s", id, "shell", script]);
    run(cmd, 9)
}
const STATUS: &str = r#"
echo brand=$(getprop ro.product.brand)
echo model=$(getprop ro.product.model)
echo android=$(getprop ro.build.version.release)
echo os=$(getprop ro.build.version.opporom)
echo ops=$(getprop gsm.operator.alpha)
echo radio=$(getprop gsm.network.type)
echo data=$(settings get global mobile_data)
echo air=$(settings get global airplane_mode_on)
echo wifi=$(settings get global wifi_on)
echo usb=$(getprop sys.usb.config)
dumpsys battery | grep -E 'level:|temperature:'
dumpsys connectivity | grep -E 'Current upstream|TetheredState' | head -n 8
ip -o -4 addr show | grep -E 'rndis|usb[0-9]|ncm' || true
"#;
pub fn status(adb: &Path, id: &str) -> Result<Phone> {
    parse(&shell(adb, id, STATUS)?)
}
pub(crate) fn parse(s: &str) -> Result<Phone> {
    let get = |k: &str| {
        s.lines()
            .find_map(|l| l.trim().strip_prefix(k))
            .unwrap_or("")
            .trim()
            .to_string()
    };
    let source = get("Current upstream interface(s):");
    let mut src = if source.is_empty() {
        get("Current upstream:")
    } else {
        source
    };
    src = src
        .trim_matches(&['[', ']'][..])
        .split(',')
        .next()
        .unwrap_or("")
        .trim()
        .into();
    let gateway = s
        .lines()
        .find(|l| l.contains(" inet ") && ["rndis", "usb", "ncm"].iter().any(|n| l.contains(n)))
        .and_then(|l| l.split_once(" inet "))
        .and_then(|(_, v)| v.split('/').next())
        .unwrap_or("")
        .to_owned();
    let usb = get("usb=");
    let tether = usb.contains("rndis")
        || usb.contains("ncm")
        || s.lines().any(|l| {
            l.contains("TetheredState")
                && (l.contains("rndis") || l.contains("usb") || l.contains("ncm"))
        });
    if get("model=").is_empty() {
        return Err("Không đọc được trạng thái Android".into());
    }
    Ok(Phone {
        brand: get("brand="),
        model: get("model="),
        android: get("android="),
        os: get("os="),
        operators: get("ops="),
        radio: get("radio="),
        battery: get("level:"),
        temp: get("temperature:")
            .parse::<f32>()
            .map(|t| format!("{:.1}", t / 10.))
            .unwrap_or_default(),
        data: get("data=") == "1",
        airplane: get("air=") == "1",
        wifi: get("wifi=") == "1",
        source: src,
        tether,
        gateway,
    })
}
pub fn in_call(adb: &Path, id: &str) -> Result<bool> {
    let info = shell(
        adb,
        id,
        "dumpsys telephony.registry | grep mCallState || true",
    )?;
    Ok(info
        .lines()
        .filter_map(|s| s.split_once("mCallState="))
        .any(|(_, n)| matches!(n.trim(), "1" | "2")))
}
// One remote script restores the radio even if the desktop loses its connection.
pub fn cycle(adb: &Path, id: &str, air: bool, secs: u32) -> Result<()> {
    let (off, on) = if air {
        (
            "cmd connectivity airplane-mode enable",
            "cmd connectivity airplane-mode disable",
        )
    } else {
        ("svc data disable", "svc data enable")
    };
    let mut cmd = Command::new(adb);
    let script=format!("trap '{on}' EXIT HUP INT TERM; {off} || exit 1; sleep {}; {on} && trap - EXIT HUP INT TERM",secs.clamp(2,30));
    cmd.args(["-s", id, "shell", &script]);
    if let Err(e) = run(cmd, secs as u64 + 15) {
        let _ = shell(adb, id, on);
        return Err(e);
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection() {
        let d=parse_list("List of devices attached\nA1 device model:J7\nB2 unauthorized\nemulator-5554 device\n192.168.1.1:5555 device");
        assert_eq!(d.len(), 2);
        assert_eq!(d[1].state, "unauthorized");
        assert!(!valid("a & b"));
    }
    #[test]
    fn wifi_is_not_mobile() {
        let a="model=PCHM10\ndata=1\nusb=rndis,none,adb\n Current upstream interface(s): [wlan0]\n 5: rndis0    inet 192.168.42.129/24 brd x";
        assert!(!parse(a).unwrap().ready());
        let p = parse(&a.replace("wlan0", "rmnet_data1")).unwrap();
        assert!(p.ready());
        assert_eq!(p.gateway, "192.168.42.129");
        assert!(!parse(&a.replace("wlan0", "null")).unwrap().ready());
    }
}
