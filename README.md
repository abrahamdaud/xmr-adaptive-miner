# XMR Adaptive Miner

Production-oriented Monero (RandomX) miner written in Rust.

Designed for **zero-freeze stability**, automatic hardware adaptation (4 GB RAM laptops → multi-socket servers), multi-pool management (10+ pools with smart failover), and strict wallet address validation.

## Core Design Principles

1. **Three isolated planes**
   - Control & Telemetry Plane (`tokio` async) — network, health checks, sensors, TUI/CLI
   - Compute Plane (native OS threads + `core_affinity`) — RandomX workers pinned to physical cores
   - RandomX Engine Bridge (safe FFI wrapper around `librandomx`) — RAII memory management

2. **Automatic hardware profiling** at startup + continuous re-calibration
   - Light Mode (≤ 4 GB RAM or small L3)
   - Fast Mode (8–16 GB)
   - Maximal Mode (≥ 32 GB + NUMA-aware when detected)

3. **Real-time anti-freeze controller** (PID-style every 500 ms)
   - Thermal, free RAM, load average, user activity, AC/battery
   - Dynamic micro-yield and worker suspension without dropping pool connection

4. **Multi-pool connection manager**
   - Active + warm standby pools
   - Continuous latency + reject-rate scoring
   - Zero-downtime failover
   - Optional hashrate splitting (disabled by default)

5. **Cryptographic wallet validation** before any mining starts
   - Prefix + length checks
   - Monero Base58 + Keccak-256 checksum
   - Uses the official `monero` crate for robust parsing

## Recommended Defaults (chosen for maximum stability + simplicity)

- **Most freeze-prone plane on low-spec devices**: Compute Plane — therefore it receives the strictest throttling and always leaves at least one core free for the OS.
- **Hashrate splitting**: Advanced option only (not default). Keeps the common path simple.
- **NUMA**: Auto-detected and enabled only when multi-node topology is present. Desktop users get zero extra complexity.

## Project Structure

```
xmr-adaptive-miner/
├── Cargo.toml
├── README.md
├── src/
│   ├── main.rs
│   ├── config.rs
│   ├── hardware.rs
│   ├── anti_freeze.rs
│   ├── pool/
│   │   ├── mod.rs
│   │   ├── manager.rs
│   │   └── score.rs
│   ├── wallet.rs
│   ├── randomx/
│   │   ├── mod.rs
│   │   └── bridge.rs
│   └── tui.rs
└── config.example.toml
```

## Quick Start (once implemented)

```bash
cargo run --release -- --wallet <your-xmr-address> --config config.toml
```

## Safety Notes

- Never requests or stores private keys / seed phrases.
- Sensitive buffers are zeroized on drop.
- Huge pages and MSR tweaks are optional and only applied when safe.

This is an architectural foundation. Full RandomX FFI integration and production hardening are the next iterative steps.
