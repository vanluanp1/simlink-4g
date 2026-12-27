use super::{engine::*, store::Settings};
use std::{path::PathBuf, time::Duration};
fn idle(c: &Client) -> View {
    loop {
        let v = c.recv.recv_timeout(Duration::from_secs(135)).unwrap();
        if v.busy.is_empty() {
            return v;
        }
    }
}
#[test]
#[ignore = "requires a specific test phone with explicit serial and disrupts mobile data"]
fn mobile() {
    let id = std::env::var("SIMLINK_TEST_SERIAL").unwrap();
    let base = PathBuf::from(".tools");
    let dir = base.join("live-check");
    std::fs::create_dir_all(&dir).unwrap();
    let cfg = Settings {
        serial: id.clone(),
        tries: 1,
        air: std::env::var("SIMLINK_TEST_AIR").as_deref() == Ok("yes"),
        ..Default::default()
    };
    cfg.save(&dir).unwrap();
    let c = Client::start(base, dir);
    let v = idle(&c);
    assert_eq!(v.id, id);
    assert!(v.ready(), "{} {}", v.reason(), v.note);
    assert!(!v.ip.ip.is_empty(), "{}", v.note);
    c.send.send(Action::Check).unwrap();
    let v = idle(&c);
    assert!(!v.error, "{}", v.note);
    c.send.send(Action::Rotate).unwrap();
    let v = idle(&c);
    assert!(v.ready(), "{}", v.note);
    let row = &v.records[0];
    println!(
        "Result: {}, time: {} s, method: {}, provider: {}",
        row.result, row.seconds, row.method, v.ip.org
    );
    assert_ne!(row.result, "Lỗi", "{}", v.note);
    assert!(!row.after.is_empty());
    assert_eq!(row.before != row.after, row.result != "Trùng IP");
}

#[test]
#[ignore = "requires an online paired Agent and interrupts mobile data once"]
fn agent_usb() {
    let base = PathBuf::from(std::env::var_os("SIMLINK_AGENT_DIR").expect("paired Agent folder"));
    assert!(base.join("agent.key").is_file() && base.join("agent.mode").is_file());
    // New personal kits can include ADB. The transport must still start in Agent mode.
    let dir = PathBuf::from(".tools").join(format!(
        "agent-usb-{}",
        chrono::Local::now().format("%Y%m%d-%H%M%S")
    ));
    std::fs::create_dir(&dir).unwrap();
    Settings {
        tries: 1,
        ..Default::default()
    }
    .save(&dir)
    .unwrap();
    let (card, phone) = crate::agent::discover(&base, "").expect("Agent via USB");
    assert_eq!(phone.brand.to_uppercase(), "OPPO");
    assert_eq!(phone.model, "PCHM10");
    assert!(phone.ready() && !phone.wifi);
    assert_eq!(crate::agent::request(&base, &card, "CALL").unwrap(), "IDLE");
    let c = Client::start(base, dir);
    let v = idle(&c);
    assert!(v.agent && v.ready() && !v.adb_found && !v.ip.ip.is_empty());
    let before = v.ip.ip;
    c.send.send(Action::Rotate).unwrap();
    let after = idle(&c);
    assert!(after.agent && after.ready() && !after.adb_found && !after.ip.ip.is_empty());
    assert_eq!(after.stats.tries, 1);
    let row = &after.records[0];
    assert_eq!(row.before, before);
    assert_eq!(row.after, after.ip.ip);
    assert_ne!(row.result, "Lỗi");
    println!(
        "USB Agent: {}, {} seconds, {}",
        row.result, row.seconds, after.ip.org
    );
}

#[test]
#[ignore = "paired USB OPPO; checks both modes without changing IP"]
fn paired_fallback() {
    let base = PathBuf::from(std::env::var_os("SIMLINK_AGENT_DIR").expect("paired folder"));
    assert!(base.join("platform-tools/adb.exe").is_file());
    let dir = PathBuf::from(".tools").join(format!(
        "fallback-{}",
        chrono::Local::now().format("%Y%m%d-%H%M%S")
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let cfg = Settings {
        auto_cell: false,
        auto_usb: false,
        ..Settings::default()
    };
    cfg.save(&dir).unwrap();
    let c = Client::start(base.clone(), dir.clone());
    let v = idle(&c);
    assert!(v.agent && v.paired && !v.adb_found);
    let failure = std::env::var_os("SIMLINK_NO_AGENT_KEY").is_some();
    if failure {
        assert!(!v.ready() && v.ip.ip.is_empty());
    } else {
        assert!(v.ready() && !v.ip.ip.is_empty());
    }
    c.send.send(Action::UseAgent(false)).unwrap();
    let v = idle(&c);
    assert!(
        !v.agent && v.paired && v.adb_found && v.ready() && !v.ip.ip.is_empty(),
        "{}",
        v.reason()
    );
    assert!(v.devices.len() == 1 && v.devices[0].model == "PCHM10");
    let id = v.id;
    c.send.send(Action::Report).unwrap();
    let report = idle(&c).report.unwrap();
    let text = std::fs::read_to_string(report).unwrap();
    assert!(text.contains("AdbFallback") && text.contains("UseAdb"));
    if failure {
        assert!(text.contains("MissingKey"));
    }
    assert!(!text.to_ascii_lowercase().contains(&id.to_ascii_lowercase()));
    assert!(!text.contains(&v.ip.ip));
    assert!(!text.contains(&v.card.as_ref().unwrap().local));
    c.send.send(Action::Check).unwrap();
    let v = idle(&c);
    assert!(v.ready() && !v.error && !v.ip.ip.is_empty());
    if !failure {
        c.send.send(Action::UseAgent(true)).unwrap();
        let v = idle(&c);
        assert!(v.agent && v.ready() && !v.adb_found && v.id.eq_ignore_ascii_case(&id));
        c.send.send(Action::UseAgent(false)).unwrap();
        let v = idle(&c);
        assert!(!v.agent && v.ready() && v.adb_found);
    }
    drop(c);
    let restarted = Client::start(base, dir);
    let v = idle(&restarted);
    assert!(v.agent && !v.adb_found && v.ready() != failure);
}
// Ten real presses of the same Rotate action as the desktop UI. Keep all records
// in one isolated history so a previously seen IPv4 triggers the actual retry.
#[test]
#[ignore = "requires an idle OPPO with both USB debugging and mobile tethering"]
fn oppo_series() {
    use std::{collections::HashMap, fs::File, io::Write, time::Instant};
    let id = std::env::var("SIMLINK_TEST_SERIAL").expect("SIMLINK_TEST_SERIAL");
    assert!(crate::adb::valid(&id));
    let base = PathBuf::from(".tools");
    let adb = base.join("platform-tools/adb.exe");
    let phone = crate::adb::status(&adb, &id).unwrap();
    assert_eq!(phone.brand.to_ascii_uppercase(), "OPPO");
    assert!(phone.ready() && !phone.wifi);
    let dir = base.join(format!(
        "oppo-series-{}",
        chrono::Local::now().format("%Y%m%d-%H%M%S")
    ));
    std::fs::create_dir(&dir).unwrap();
    let cfg = Settings {
        serial: id.clone(),
        ..Default::default()
    };
    assert!(cfg.air && cfg.skip_seen);
    assert_eq!((cfg.pause, cfg.tries), (10, 3));
    cfg.save(&dir).unwrap();
    let mut report = File::create(dir.join("rounds.csv")).unwrap();
    writeln!(
        report,
        "round,attempts,first_success,success,duration_ms,initial,final,service"
    )
    .unwrap();
    let c = Client::start(base, dir);
    let mut prev = idle(&c);
    assert!(prev.ready() && !prev.ip.ip.is_empty(), "{}", prev.reason());
    assert_eq!(prev.cfg, cfg);
    let mut labels = HashMap::new();
    labels.insert(prev.ip.ip.clone(), 0);
    let mut wins = 0;
    let mut firsts = 0;
    for round in 1..=10 {
        assert_eq!(prev.id, id);
        assert!(prev.ready());
        let calls =
            crate::adb::shell(&adb, &id, "dumpsys telephony.registry | grep mCallState").unwrap();
        assert!(
            !calls.trim().is_empty() && calls.lines().all(|l| l.trim() == "mCallState=0"),
            "Call in progress or state unavailable"
        );
        let started = Instant::now();
        c.send.send(Action::Rotate).unwrap();
        // Ignore periodic idle snapshots queued before the command was accepted.
        loop {
            let event = c.recv.recv_timeout(Duration::from_secs(120)).unwrap();
            if !event.busy.is_empty() {
                break;
            }
        }
        let v = idle(&c);
        let ms = started.elapsed().as_millis();
        let n = v.stats.tries - prev.stats.tries;
        assert!((1..=cfg.tries).contains(&n), "No complete radio attempt");
        let rows = &v.records[..n as usize];
        let before = rows.last().unwrap().before.clone();
        let count = labels.len();
        let old = *labels.entry(before).or_insert(count);
        let mut new_ip = false;
        for r in rows.iter().rev() {
            assert_eq!(r.method, "Máy bay");
            if !r.after.is_empty() {
                new_ip = r.after != r.before && !labels.contains_key(&r.after);
                let count = labels.len();
                labels.entry(r.after.clone()).or_insert(count);
                assert_eq!(new_ip, r.result == "Đã đổi");
            } else {
                new_ip = false;
            }
        }
        let win = new_ip && !v.error;
        let first = win && n == 1;
        wins += u32::from(win);
        firsts += u32::from(first);
        let end = labels
            .get(&rows[0].after)
            .map(|i| format!("IP{i:02}"))
            .unwrap_or_default();
        writeln!(
            report,
            "{round},{n},{first},{win},{ms},IP{old:02},{end},{}",
            v.ip.host
        )
        .unwrap();
        report.flush().unwrap();
        println!(
            "Round {round}/10 | {} | {n} attempts | {ms} ms | {wins} new, {firsts} first try",
            rows[0].result
        );
        assert!(v.ready(), "USB lost after radio recovery");
        prev = v;
        if round < 10 {
            std::thread::sleep(Duration::from_secs(3));
        }
    }
    println!(
        "Completed: {wins}/10 new, {firsts}/10 on first try, {} attempts",
        prev.stats.tries
    );
}
