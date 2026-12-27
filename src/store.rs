use crate::Result;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
pub fn data_dir(base: &Path) -> PathBuf {
    if base.join("portable.flag").exists() {
        base.join("runtime")
    } else {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| base.into())
            .join("SimLink")
    }
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub serial: String,
    pub pause: u32,
    pub tries: u32,
    pub air: bool,
    pub minutes: u32,
    pub limit: u32,
    pub skip_seen: bool,
    pub auto_usb: bool,
    pub auto_cell: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            serial: String::new(),
            pause: 10,
            tries: 3,
            air: true,
            minutes: 10,
            limit: 5,
            skip_seen: true,
            auto_usb: true,
            auto_cell: false,
        }
    }
}
impl Settings {
    pub fn load(dir: &Path) -> Self {
        let mut s: Self = fs::read_to_string(dir.join("config.toml"))
            .ok()
            .and_then(|s| toml::from_str(&s).ok())
            .unwrap_or_default();
        s.pause = s.pause.clamp(2, 30);
        s.tries = s.tries.clamp(1, 5);
        s.minutes = s.minutes.clamp(1, 1440);
        s.limit = s.limit.clamp(1, 1000);
        s
    }
    pub fn save(&self, dir: &Path) -> Result<()> {
        let text = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(dir.join("config.tmp"), text)
            .and_then(|_| fs::rename(dir.join("config.tmp"), dir.join("config.toml")))
            .map_err(|e| e.to_string())
    }
}
pub fn now() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}
pub fn log(dir: &Path, msg: &str) {
    let path = dir.join("simlink.log");
    if path.metadata().is_ok_and(|m| m.len() > 1000000) {
        let _ = fs::rename(&path, dir.join("previous.log"));
    }
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{}  {}", now(), msg.replace(['\r', '\n'], " "));
    }
}
#[derive(Clone, Debug, Default)]
pub struct Record {
    pub time: String,
    pub before: String,
    pub after: String,
    pub seconds: u64,
    pub result: String,
    pub method: String,
    pub detail: String,
}
#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub success: u32,
    pub tries: u32,
    pub unique: u32,
}
fn err(e: rusqlite::Error) -> String {
    e.to_string()
}
pub struct History(Connection);
impl History {
    pub fn open(dir: &Path) -> Result<Self> {
        let c = Connection::open(dir.join("history.sqlite")).map_err(err)?;
        c.execute_batch("CREATE TABLE IF NOT EXISTS history (id INTEGER PRIMARY KEY,serial TEXT NOT NULL,ts TEXT,old TEXT,new TEXT,elapsed INTEGER,result TEXT,method TEXT,detail TEXT);
            CREATE INDEX IF NOT EXISTS by_device ON history(serial,id);").map_err(err)?;
        Ok(Self(c))
    }
    pub fn add(&self, serial: &str, r: &Record) -> Result<()> {
        self.0.execute("INSERT INTO history(serial,ts,old,new,elapsed,result,method,detail) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",params![serial,r.time,r.before,r.after,r.seconds,r.result,r.method,r.detail]).map_err(err)?;
        Ok(())
    }
    pub fn seen(&self, s: &str, ip: &str) -> bool {
        self.0
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM history WHERE serial=?1 AND (old=?2 OR new=?2))",
                params![s, ip],
                |r| r.get(0),
            )
            .unwrap_or(true)
    }
    pub fn recent(&self, s: &str, limit: i32) -> Result<Vec<Record>> {
        let mut st=self.0.prepare("SELECT ts,old,new,elapsed,result,method,detail FROM history WHERE serial=?1 ORDER BY id DESC LIMIT ?2").map_err(err)?;
        let rows = st
            .query_map(params![s, limit], |r| {
                Ok(Record {
                    time: r.get(0)?,
                    before: r.get(1)?,
                    after: r.get(2)?,
                    seconds: r.get(3)?,
                    result: r.get(4)?,
                    method: r.get(5)?,
                    detail: r.get(6)?,
                })
            })
            .map_err(err)?;
        rows.collect::<rusqlite::Result<_>>().map_err(err)
    }
    pub fn stats(&self, s: &str) -> Stats {
        self.0.query_row("SELECT coalesce(sum(result IN ('Đã đổi','Đã dùng')),0),count(*),(SELECT count(*) FROM (SELECT old FROM history WHERE serial=?1 AND old!='' UNION SELECT new FROM history WHERE serial=?1 AND new!='')) FROM history WHERE serial=?1 AND method!='Kiểm tra'",[s],|r|Ok(Stats{success:r.get(0)?,tries:r.get(1)?,unique:r.get(2)?})).unwrap_or_default()
    }
    pub fn clear(&self, s: &str) -> Result<()> {
        self.0
            .execute("DELETE FROM history WHERE serial=?1", [s])
            .map_err(err)?;
        Ok(())
    }
    pub fn export(&self, s: &str, dir: &Path) -> Result<PathBuf> {
        let path = dir.join(format!(
            "SimLink-{}.csv",
            chrono::Local::now().format("%Y%m%d-%H%M%S")
        ));
        let mut csv = String::from(
            "\u{feff}Thời gian,IP trước,IP sau,Số giây,Kết quả,Phương thức,Ghi chú\r\n",
        );
        for r in self.recent(s, -1)? {
            let cols = [
                r.time,
                r.before,
                r.after,
                r.seconds.to_string(),
                r.result,
                r.method,
                r.detail,
            ];
            csv.push_str(
                &cols
                    .iter()
                    .map(|x| {
                        let prefix = if x.trim_start().starts_with(['=', '+', '-', '@']) {
                            "'"
                        } else {
                            ""
                        };
                        format!("\"{}{}\"", prefix, x.replace('"', "\"\""))
                    })
                    .collect::<Vec<_>>()
                    .join(","),
            );
            csv.push_str("\r\n");
        }
        fs::write(&path, csv).map_err(|e| e.to_string())?;
        Ok(path)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_rotation_and_explicit_overrides() {
        let cfg: Settings = toml::from_str("").unwrap();
        assert_eq!(
            (cfg.air, cfg.pause, cfg.tries, cfg.skip_seen),
            (true, 10, 3, true)
        );
        let saved: Settings =
            toml::from_str("air=false\npause=6\ntries=1\nskip_seen=false").unwrap();
        assert_eq!(
            (saved.air, saved.pause, saved.tries, saved.skip_seen),
            (false, 6, 1, false)
        );
    }

    #[test]
    fn persistence() {
        let d = std::env::temp_dir().join(format!("simlink-test-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let h = History::open(&d).unwrap();
        h.clear("test").unwrap();
        h.add(
            "test",
            &Record {
                before: "1.1.1.1".into(),
                after: "8.8.8.8".into(),
                result: "Đã đổi".into(),
                detail: "=1+1".into(),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(h.seen("test", "1.1.1.1"));
        assert!(!h.seen("other", "1.1.1.1"));
        assert_eq!(h.stats("test").unique, 2);
        assert_eq!(h.stats("test").success, 1);
        let f = h.export("test", &d).unwrap();
        assert!(fs::read_to_string(&f).unwrap().contains("'=1+1"));
        h.clear("test").unwrap();
        assert!(h.recent("test", 10).unwrap().is_empty());
        let c = Settings {
            tries: 70,
            ..Default::default()
        };
        c.save(&d).unwrap();
        assert_eq!(Settings::load(&d).tries, 5);
        drop(h);
        for p in [f, d.join("history.sqlite"), d.join("config.toml")] {
            let _ = fs::remove_file(p);
        }
        let _ = fs::remove_dir(d);
    }
}
