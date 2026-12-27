<p align="center">
  <img src="assets/icon-256.png" alt="SimLink 4G" width="108" height="108" />
</p>

<h1 align="center">SimLink 4G</h1>

<p align="center">
  <strong>Zero-Root Cellular 4G USB Modem Control Plane, Deterministic IP Rotation Engine &amp; Authenticated Android USB Agent for Windows.</strong>
</p>

<p align="center">
  <a href="https://github.com/vanluanp1/simlink-4g/actions/workflows/ci.yml">
    <img alt="CI" src="https://github.com/vanluanp1/simlink-4g/actions/workflows/ci.yml/badge.svg" />
  </a>
  <img alt="Rust 2021" src="https://img.shields.io/badge/Rust-2021%20Native%20Desktop-orange?logo=rust" />
  <img alt="Android Agent" src="https://img.shields.io/badge/Android%20Agent-Java%20(Zero%20Root)-3ddc84?logo=android&logoColor=white" />
  <img alt="Platform" src="https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64%20%7C%20Android%2010%2B-2563eb" />
  <img alt="Protocol" src="https://img.shields.io/badge/USB%20Protocol-SL1%20HMAC--SHA256-10b981" />
  <img alt="Version" src="https://img.shields.io/badge/Release-v1.1.2-0f766e" />
  <a href="LICENSE">
    <img alt="License: MIT" src="https://img.shields.io/badge/License-MIT-slate" />
  </a>
</p>

<p align="center">
  <strong>English</strong> ·
  <a href="docs/README.vi.md">Tiếng Việt</a> ·
  <a href="docs/ARCHITECTURE.md">Architecture</a> ·
  <a href="docs/AGENT_DEV.md">Agent Protocol</a> ·
  <a href="docs/IP_ROTATION.md">IP Rotation</a> ·
  <a href="docs/DIAGNOSTICS.md">Diagnostics</a> ·
  <a href="SECURITY.md">Security</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

---

## Overview

**SimLink 4G** is a native Windows x64 desktop control plane (written in **Rust** with `eframe`/`egui` + OpenGL) paired with a lightweight, Gradle-free **Android Agent** (Java, zero root) that turns an Android smartphone into a verifiable, programmable **4G/LTE USB modem** over standard **USB RNDIS** tethering.

Unlike ad-hoc ADB scripts or proxy wrappers that silently leak onto LAN/Wi-Fi, SimLink enforces end-to-end network verification at both the Windows Winsock/WFP layer and the Android kernel/connectivity layer:

- **Single-Binary Native Desktop App (No Electron / No Runtime Dependencies)**: Compiles to a standalone Windows x64 executable with bundled SQLite (`rusqlite`), native Win32 IP Helper / WFP / SetupAPI integration, and a dark-mode 5-tab UI.
- **Zero-Root Authenticated Android USB Agent (`SL1` Protocol)**: Eliminates sharing ADB RSA keys across workstations. A trusted host activates a local shell-level `Bridge` (`UID 2000`) on Android; secondary PCs communicate strictly over the private USB RNDIS subnet using mutual **HMAC-SHA256** authentication with per-connection random nonces and a strict command allowlist.
- **Opt-In Device-Pinned ADB Fallback**: Paired private kits default to **Agent mode** on every launch and never silently fall back on error. Operators can explicitly switch to **ADB fallback** for the current session, cryptographically filtered to the pinned phone's USB serial SHA-256 hash.
- **USB-Pinned Public IP Verification**: Maps each Windows RNDIS adapter back to its composite USB parent serial via Win32 SetupAPI (`CM_Get_Parent` / `CM_Get_Device_IDW`), binds outbound TLS sockets directly to the USB interface (`IP_UNICAST_IF` / `IPV6_UNICAST_IF`), and verifies Android cellular upstream (`rmnet*`, `ccmni*`, `pdp*`, `wwan*`) both before and after measurement—preventing false reads from Wi-Fi or host LAN.
- **Deterministic IP Rotation & Auto-Recovery**: Supports Airplane Mode and Mobile Data reset cycles with `mCallState` call-safety checks, shell `trap` radio recovery if the cable or process drops mid-cycle, historical IP deduplication in SQLite, bounded retries, and an in-memory scheduler with automatic failure circuit-breaking.
- **Session-Scoped Windows Routing & WFP Kill-Switch**: Offers **Default** (probe-only USB binding), **Prefer 4G** (lowers USB IPv4 interface metric via `SetIpInterfaceEntry` with automatic restoration), and **USB 4G Only** (dynamic Windows Filtering Platform session blocking non-USB outbound IPv4/IPv6 while preserving loopback).
- **Privacy-Safe Support Diagnostics**: Emits structured, typed-enum diagnostic events (`diagnostics.jsonl`) and exports one-click support bundles (`SimLink-Log-*.txt`) guaranteed to exclude real IPs, serials, pairing keys, SQLite history, and local paths.

### Designed For

- **Mobile Carrier QA & Telecom Testing**: Validate carrier-grade NAT (CGNAT) IP rotation behavior, LTE reconnect latency, and mobile-originated traffic routing directly from Windows workstations.
- **Geo-Distributed Application & Network Verification**: Route desktop tests and browsers over real residential mobile carrier egress with auditable IPv4/IPv6 history and CSV reporting.
- **Portable Workstation Operations**: Deploy a single paired USB phone across multiple trusted Windows PCs without distributing ADB developer keys or rooting the device.

---

## System Architecture

Internet traffic flows directly between Android and Windows over **USB RNDIS**. SimLink orchestrates device state, radio cycling, interface pinning, routing policy, and telemetry without proxying bulk data.

```mermaid
flowchart LR
  subgraph Windows["Windows x64 Desktop (Rust)"]
    UI["egui UI (5 Tabs)"] -->|Action mpsc| ENG["Sequential Worker Engine"]
    ENG -->|View Snapshot| UI
    ENG -->|Paired Mode (Default)| AGT["SL1 Agent Client<br/>HMAC-SHA256 :39662"]
    ENG -->|Standalone / Opt-in Fallback| ADB["ADB Runner<br/>(-s SERIAL)"]
    ENG --> NET["WinSock + Schannel TLS<br/>IP_UNICAST_IF / SetupAPI"]
    ENG --> RTE["IP Helper + Dynamic WFP<br/>Metric & Kill-Switch"]
    ENG --> DB["SQLite + TOML +<br/>Typed Diagnostics"]
  end

  subgraph Android["Android Phone (Zero Root)"]
    SVC["AgentService<br/>USB Subnet :39662"] -->|SL1 Loopback :39661| BRG["Bridge (UID 2000)<br/>Allowlist + Trap Recovery"]
    KEYS["Keys ContentProvider<br/>32B pc / local secrets"] -.->|DUMP + UID 2000| BRG
    KEYS -.-> SVC
    ADB --> OS["Android Connectivity /<br/>Telephony / RNDIS"]
    BRG --> OS
  end

  AGT -->|Private USB Subnet| SVC
  NET -->|Pinned Socket| NIC["Windows USB RNDIS Card"]
  NIC <-->|USB Cable| OS
  OS <-->|LTE / 4G| ISP["Mobile Carrier Network"]
```

### Core Engineering Design

| Subsystem | Implementation | Key Guarantee |
| --- | --- | --- |
| **Desktop Concurrency** | Single background worker thread (`mpsc` channels, 6s poll cadence) | Prevents overlapping cellular radio toggles; UI never blocks on I/O. |
| **USB Adapter Resolution** | `GetAdaptersAddresses` + Registry `PnpInstanceID` + `CM_Get_Parent` | Matches the exact Windows RNDIS card to the phone's USB composite serial; never drifts to another phone if unplugged. |
| **Public IP Probing** | Raw `socket2` + `setsockopt(IP_UNICAST_IF)` + `native-tls` (Schannel) | Bypasses Windows LAN default gateway and HTTP proxy env vars; checks `ipinfo.io` with fallback to `api.ipify.org` and `checkip.amazonaws.com` (+ `api6.ipify.org` for global IPv6). |
| **Agent Wire Protocol (`SL1`)** | One TCP connection per op, 16-byte server/client nonces, HMAC-SHA256 | Mutual authentication & integrity; strict allowlist (`STATUS`, `CALL`, `CELL`, `AIR-n`, `DATA-n`); `REBOOT`/`USB`/`STOP` are strictly local-only on the phone. |
| **Radio Recovery** | Remote `sh` script with `trap '<enable>' EXIT HUP INT TERM` + 50s restore loop | Always attempts to re-enable cellular radio even if USB disconnects or the user clicks cancel mid-cycle. |
| **Routing Guard** | `Guard` RAII struct owning saved IPv4 metric + `FWPM_SESSION_FLAG_DYNAMIC` | Automatically restores interface metric and tears down WFP filters on exit or crash. |
| **Local Storage** | Bundled SQLite (`history.sqlite`), atomic `config.toml`, rotating logs | Fully offline; CSV export includes UTF-8 BOM and spreadsheet formula escaping (`=`, `+`, `-`, `@`). |

---

## Feature Breakdown

### 1. Five-Tab Native Interface
- **Tổng quan (Overview)**: Live public IPv4/IPv6 display with ASN/country, one-click copy, **Check IP**, **Rotate 4G IP** (with cancel-next-retry support), Windows route preference indicator, automatic rotation schedule toggle, and recent activity feed.
- **Thiết bị (Device)**: Explicit device selector by USB serial, Agent ↔ ADB Fallback switcher (for paired kits), live telemetry (Android/ROM version, SIM operators, battery level & temperature, upstream interface, local USB IPv4), **Switch to 4G SIM** (disables Wi-Fi, enables mobile data), **Enable USB Tethering**, and Windows routing mode selector.
- **Lịch sử (History)**: Per-device SQLite audit log (up to 500 recent entries in UI, full export to CSV), search filter by IP or verdict (`Đã đổi`, `Đã dùng`, `Trùng IP`, `Đã đo`, `Lỗi`), click-to-copy IPs, and per-device clear.
- **Cài đặt (Settings)**: Rotation method (**Airplane Mode** vs **Mobile Data**), pause duration (`2–30s`), max attempts per round (`1–5`), skip-previously-seen-IP toggle, scheduler interval (`1–1440 min`) & round cap (`1–1000`), and reconnect automation toggles.
- **Nhật ký (Logs & Support)**: Live event log viewer, quick shortcut to data directory, and one-click **Export Support Log** (`SimLink-Log-*.txt`) that works even when offline or SQLite is damaged.

### 2. Windows Network Routing Modes

| Mode | Scope | Admin Required | Behavior |
| --- | --- | :---: | --- |
| **Default** (*Mặc định*) | SimLink probes only | No | Preserves Windows routing table. Only SimLink's IP checks bind explicitly to the USB card. |
| **Prefer 4G** (*Ưu tiên 4G*) | System IPv4 preference | Yes | Sets USB card IPv4 metric to `1` during the session and restores the original metric on reset/exit. |
| **USB 4G Only** (*Chỉ USB 4G*) | System outbound IPv4 + IPv6 | Yes | Adds dynamic WFP block filters on outbound IPv4/IPv6 packets for all interfaces except the selected USB card and loopback. |

> **Note**: Both elevated modes are session-scoped and never persisted across app restarts. See [docs/NETWORK.md](docs/NETWORK.md) and [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) for recovery details.

### 3. Verified Hardware Benchmarks

Hardware validation results recorded on **OPPO PCHM10** (Android 10, ColorOS V7.1, dual SIM, VNPT LTE, Windows 10 x64 with concurrent LAN) are documented in [docs/PROJECT_STATUS.md](docs/PROJECT_STATUS.md) and [docs/OPPO_TEST_1.0.1.md](docs/OPPO_TEST_1.0.1.md):

| Verification Run | Mode | Configuration | Outcome |
| --- | --- | --- | --- |
| **10-Round Rotation Series** (v1.0.1) | ADB (`live::oppo_series`) | Airplane 10s, max 3 tries, `skip_seen=true` | **10/10 unique IPv4s (100%)**, 10/10 on first attempt, avg **18.60s/round** (`17.45s–20.60s`), SQLite & CSV cross-verified |
| **Live APK USB Rotation** (v1.1.0) | Paired Agent (`live::agent_usb`) | Clean extracted kit without ADB on `PATH` | Verified new IPv4 via USB Agent in **15s** (1 attempt) |
| **Fallback & Privacy Audit** (v1.1.2) | Paired Agent + ADB Fallback (`live::paired_fallback`) | Valid key & missing-key scenarios | Confirmed zero auto-fallback on `MissingKey`, clean opt-in ADB switch, and zero PII/IP/serial/key leakage in exported `.txt` reports |

*Note: Carrier IP assignment depends on mobile operator pool policies; past hardware benchmark runs describe observed test conditions and do not guarantee future carrier behavior.*

---

## Quick Start

### Option A: Paired Agent Mode (Recommended for Multi-PC Use)

1. **Trusted PC (One-Time Activation)**:
   - Extract `SimLink-Agent-Kit-1.1.2.zip`, unlock your Android phone with USB debugging enabled, and run `Activate-Agent.cmd`.
   - Approve installation of `SimLink-Agent-1.1.0.apk` on the device, open **SimLink Agent**, and wait for **Sẵn sàng qua USB** (*Ready over USB*).
   - Confirm the activator prints `Verified: Agent is connected to mobile data over USB.`
2. **Secondary Trusted PCs**:
   - Copy **only** `PC-KHAC/SimLink-PC-Private.zip` to trusted Windows 10/11 x64 machines, extract it, and run `SimLink.exe`.
   - Keep `agent.key` and `agent.mode` alongside `SimLink.exe`. **Never publish or share `SimLink-PC-Private.zip` publicly.**
   - After an Android reboot, re-run `Activate-Agent.cmd` on the original trusted PC to restart the zero-root `Bridge`.

### Option B: Standalone ADB Mode (Portable or Installer)

1. Extract `SimLink-Portable-1.1.2-x64.zip` (keeps data in `./runtime`) or run `SimLink-Setup-1.1.2-x64.exe` (stores data in `%LOCALAPPDATA%\SimLink`).
2. Enable **USB Debugging** and **USB Tethering** on the Android device, select your data SIM, and open `SimLink.exe`.
3. Select the phone in **Thiết bị**, switch to 4G SIM if Wi-Fi is active, then measure or rotate IPs from **Tổng quan**.

### CLI Utilities

```powershell
# Export a redacted support report without opening the GUI (also wrapped by Xuat-Log.cmd)
.\SimLink.exe --export-log --open

# Probe paired USB Agent readiness (Exit codes: 0 = ready on cellular, 3 = connected/not ready, 4 = unreachable)
.\SimLink.exe --agent-check
```

---

## Building from Source

### Prerequisites

- **Windows 10/11 x64** with PowerShell
- **Rust** stable toolchain (`x86_64-pc-windows-gnu`) with `rustfmt` and `clippy`
- **MinGW-w64** (`w64devkit` or MSYS2 MinGW64) providing `windres.exe`, `dlltool.exe`, `as.exe`
- *(Optional, for Android APK)* **JDK 17**, **Android SDK Platform 29** (`android.jar`), and **Build Tools 34** (`aapt`, `zipalign`, `d8.jar`, `apksigner.jar`)
- *(Optional, for packaging)* **Android Platform Tools** and **Inno Setup 6**

### Desktop Build & Automated Tests

```powershell
. .\scripts\env.ps1
cargo fmt --check
cargo clippy --locked --release --all-targets -- -D warnings
cargo test --locked --release
cargo build --locked --release
```

### Android Agent Build & Cross-Language Protocol Test

```powershell
.\scripts\build-agent.ps1
cargo test --release --locked agent::tests::java_wire_compatibility -- --ignored --exact --nocapture
```

### Release Packaging

```powershell
.\scripts\release.ps1
.\scripts\package-agent.ps1
```

Detailed setup and troubleshooting instructions are available in [docs/BUILD.md](docs/BUILD.md), [docs/AGENT_DEV.md](docs/AGENT_DEV.md), and [docs/RELEASE.md](docs/RELEASE.md).

---

## Repository Layout

```text
.
├── src/
│   ├── main.rs            # Single-instance mutex, CLI flags (--export-log, --agent-check), eframe entrypoint
│   ├── ui.rs              # 5-tab egui dark-mode desktop interface & confirmation modals
│   ├── ui/spec.rs         # Automated headless egui interaction tests
│   ├── engine.rs          # Sequential worker loop, IP rotation state machine, scheduler
│   ├── agent.rs           # SL1 HMAC-SHA256 USB client & device SHA-256 pinning
│   ├── adb.rs             # Hidden ADB process runner, phone state parser, trap-protected radio cycle
│   ├── net.rs             # Win32 SetupAPI USB-to-serial mapping, IP_UNICAST_IF pinned TLS IP prober
│   ├── route.rs           # IP Helper metric controller & dynamic WFP outbound filter session
│   ├── store.rs           # Atomic TOML config, bundled SQLite history, safe CSV exporter
│   ├── diagnostics.rs     # Typed-enum JSONL ring buffer & zero-PII support report renderer
│   └── live.rs            # Explicit #[ignore] hardware-in-the-loop verification suites
├── android/
│   ├── AndroidManifest.xml
│   ├── src/
│   │   ├── MainActivity.java  # On-device control UI, local reboot confirmation & key revocation
│   │   ├── AgentService.java  # Foreground service, USB RNDIS watcher & subnet-scoped TCP listener
│   │   ├── Bridge.java        # Shell-privileged (UID 2000) loopback command executor
│   │   ├── Keys.java          # Private 32-byte key generator & UID-2000-only ContentProvider
│   │   └── Wire.java          # SL1 bidirectional HMAC-SHA256 framing & remote allowlist
│   └── tests/                 # WireTest.java (Rust↔Java interop) & UsbProbe.java
├── scripts/               # Build, environment, activation (Activate-Agent.ps1), and release automation
├── installer/             # Inno Setup 6 per-user installer script (SimLink.iss)
├── assets/                # Windows icon (.ico / icon-256.png) and Win32 version resource (app.rc)
└── docs/                  # Full technical documentation index, architecture, testing & Vietnamese guides
```

---

## Known Limitations & Roadmap

Current verified scope and open engineering items (see [ROADMAP.md](ROADMAP.md) and [docs/PROJECT_STATUS.md](docs/PROJECT_STATUS.md)):

- **Verified Hardware**: End-to-end validation completed on **OPPO PCHM10** (Android 10 / ColorOS V7.1) and Windows 10 x64. Compatibility on Windows 11, additional Android OEMs/ROMs, and public carrier IPv6 paths requires field validation.
- **Elevated Routing Modes**: **Prefer 4G** and **USB 4G Only** (WFP) implement transactional rollback and RAII cleanup, but require local administrator end-to-end testing on each target workstation before production reliance.
- **Single-Modem Scope**: Currently manages one selected USB modem per instance; multi-modem concurrent orchestration is tracked on the roadmap.
- **Code Signing & Packaging**: Windows binaries and Inno Setup installer are currently unsigned; Authenticode signing and optional system-tray minimization are planned.

---

## Documentation Index

| Document | Topic |
| --- | --- |
| [docs/README.vi.md](docs/README.vi.md) | Complete Vietnamese User Guide (*Hướng dẫn sử dụng tiếng Việt*) |
| [docs/INDEX.md](docs/INDEX.md) | Full technical documentation index |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Module graph, threading model & data flow |
| [docs/DECISIONS.md](docs/DECISIONS.md) | Architecture Decision Records (ADRs) & trade-offs |
| [docs/AGENT.md](docs/AGENT.md) & [docs/AGENT_DEV.md](docs/AGENT_DEV.md) | Android Agent setup, pairing lifecycle & `SL1` protocol spec |
| [docs/NETWORK.md](docs/NETWORK.md) & [docs/IP_ROTATION.md](docs/IP_ROTATION.md) | USB adapter binding, TLS probing, WFP & rotation state machine |
| [docs/DIAGNOSTICS.md](docs/DIAGNOSTICS.md) | Support report schema & error code reference |
| [docs/TESTING.md](docs/TESTING.md) | Automated, cross-language & hardware-in-the-loop test procedures |
| [SECURITY.md](SECURITY.md) | Threat model, key handling & vulnerability reporting |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Engineering standards & PR checklist |

---

## License

Released under the [MIT License](LICENSE). Third-party Rust crate licenses are collected automatically during release builds into `THIRD_PARTY.txt`; Android Platform Tools remain subject to their upstream `NOTICE.txt`.
