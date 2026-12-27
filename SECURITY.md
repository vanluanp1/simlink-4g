# Security Policy

## Architecture & Trust Boundaries

SimLink 4G is designed as a **local-only, zero-root** cellular USB modem controller. Its security model enforces strict isolation between the desktop host, the Android control bridge, and external networks:

1. **No Root & No ADB Key Sharing**:
   - The Android companion app (`vn.simlink.agent`) never requires root access.
   - `Bridge` runs under Android shell privileges (`UID 2000`) activated locally from a trusted computer via ADB and automatically terminates when Android reboots.
   - ADB RSA keys are never copied, bundled, or transferred into `SimLink-PC-Private.zip` or any release artifact.

2. **Mutual HMAC-SHA256 Authentication (`SL1` Protocol)**:
   - `Keys` (`ContentProvider`) generates two independent 32-byte random secrets (`local` and `pc`) stored privately with `android:allowBackup="false"`. Access is restricted to `UID 2000` with `android.permission.DUMP` read-only permission.
   - `Bridge` binds exclusively to `127.0.0.1:39661`.
   - `AgentService` binds exclusively to the USB RNDIS/NCM IPv4 address on TCP port `39662` and verifies that the peer address belongs to the same USB subnet.
   - Every TCP connection carries a single request with fresh 16-byte random nonces from both sides and bidirectional HMAC-SHA256 verification (`Q:<nonce>:<client>:<op>` / `R:<nonce>:<client>:<op>:<body>`).

3. **Strict Command Allowlist**:
   - Remote USB clients may only invoke `STATUS`, `CALL`, `CELL`, `AIR-<2..30>`, and `DATA-<2..30>`.
   - Arbitrary shell commands are rejected at both the wire parser and bridge dispatcher.
   - Privileged local actions (`USB`, `USBSTATE`, `PING`, `STOP`, `REBOOT`) are never exposed over the USB listener; `REBOOT` requires explicit on-device confirmation.

4. **Device Pinning & Zero Auto-Fallback**:
   - Paired PC kits store `agent.mode` containing the lowercase SHA-256 hash of the paired phone's USB serial.
   - Missing or invalid `agent.key` never silently falls back to ADB; ADB fallback is opt-in per session and filtered strictly to the pinned device.

5. **Privacy-Safe Support Diagnostics**:
   - Exported support reports (`SimLink-Log-*.txt`) are rendered exclusively from typed enums, counters, and boolean flags (`diagnostics.jsonl`). Raw logs, IP addresses, device serials, pairing keys, SQLite history, and local filesystem paths are never included.

## Handling Private Material

Never commit, share publicly, or attach to GitHub issues:
- `agent.key`, `agent.mode`, or `PC-KHAC/SimLink-PC-Private.zip`
- Android release keystores (`*.p12`, `*.jks`, `signing.pass`)
- Raw runtime logs (`simlink.log`, `previous.log`), `history.sqlite`, or `config.toml`
- Real device serial numbers or public IP addresses

If a paired PC kit is lost or exposed, tap **Thu hồi quyền tất cả PC** (*Revoke all PCs*) in **SimLink Agent** on Android, re-enable Agent, and re-run `Activate-Agent.cmd` on your trusted PC to rotate the pairing key.

## Reporting a Vulnerability

If you discover a security issue, please **do not** open a public issue with exploit details or sensitive artifacts. Instead, report it privately via [GitHub Security Advisories](https://github.com/vanluanp1/simlink-4g/security/advisories/new) with reproduction steps, affected component (`desktop` or `android-agent`), and impact assessment.
