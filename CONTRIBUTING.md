# Contributing to SimLink 4G

Thank you for your interest in contributing to **SimLink 4G**. Please read this guide along with [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), [docs/DECISIONS.md](docs/DECISIONS.md), and [docs/PROJECT_STATUS.md](docs/PROJECT_STATUS.md) before opening a pull request.

## Engineering Principles

1. **No Secrets or Hardware Identifiers**: Never hard-code real device serials, IP addresses, ADB RSA keys, `agent.key`, or signing credentials in code, tests, docs, or release archives.
2. **Explicit Device Targeting**: Every Android ADB command must explicitly target the selected device via `-s <SERIAL>` preserving original character case. Never silently switch to another connected phone if the selected phone disconnects.
3. **Single-Worker Radio Control**: The `egui` UI communicates strictly via the `mpsc` `Action` channel and never blocks rendering. Only one cellular radio control operation runs at a time; cancelling a rotation stops subsequent retries while always attempting to restore the active radio state.
4. **Verified USB-Pinned Measurements**: Always verify the Android cellular upstream (`rmnet*`, `ccmni*`, etc.) and Windows USB adapter both before and after each public IP check. Compare the same address family through the same provider, and never fall back to the default Windows LAN/Wi-Fi route.

## Development Workflow

### Rust Desktop (Windows x64 GNU)

```powershell
. .\scripts\env.ps1
cargo fmt --check
cargo clippy --locked --release --all-targets -- -D warnings
cargo test --locked --release
```

### Android Agent (Java, Gradle-free)

Requires JDK 17, Android SDK Platform 29 (`android.jar`), and Build Tools 34 (`aapt`, `zipalign`, `d8.jar`, `apksigner.jar`). See [docs/AGENT_DEV.md](docs/AGENT_DEV.md) for layout details.

```powershell
.\scripts\build-agent.ps1
cargo test --release --locked agent::tests::java_wire_compatibility -- --ignored --exact --nocapture
```

### Hardware-in-the-Loop Tests

Tests marked `#[ignore]` in [src/live.rs](src/live.rs) and [src/route.rs](src/route.rs) interact with physical Android hardware, interrupt cellular service, or validate Windows Filtering Platform (WFP) transactions. **Do not run all ignored tests blindly.** Review [docs/TESTING.md](docs/TESTING.md) before executing any hardware test.

## Pull Request Checklist

- [ ] Code formatted with `cargo fmt`
- [ ] Zero Clippy warnings (`cargo clippy --locked --release --all-targets -- -D warnings`)
- [ ] All default automated tests pass (`cargo test --locked --release`)
- [ ] Relevant documentation and [CHANGELOG.md](CHANGELOG.md) updated
- [ ] No runtime files, `.tools/`, `target/`, `dist/`, keys, or personal data included
