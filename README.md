# XMR Adaptive Miner

**Production-oriented adaptive Monero (RandomX) miner written in pure Rust architecture.**

Designed from the ground up for:

- **Zero-freeze stability** on everything from 4 GB laptops to multi-socket servers
- Automatic hardware detection and mode selection (Light / Fast / Maximal)
- Real-time anti-freeze controller that protects system responsiveness
- Multi-pool support (10+ pools) with continuous health scoring and zero-downtime failover
- Strict cryptographic wallet address validation before any work starts
- Clean separation of concerns using three isolated planes

## Architecture Overview

```
┌──────────────────────────────────────────────────────────┐
│                 Control & Telemetry Plane (tokio)          │
│   network • pool health • sensors • anti-freeze • TUI/CLI  │
├──────────────────────────────────────────────────────────┤
│                 Compute Plane (native threads)             │
│   core-affinity pinned workers • RandomX hash loops        │
├──────────────────────────────────────────────────────────┤
│              RandomX Engine Bridge (safe FFI)              │
│   RAII dataset/cache management • epoch handling           │
└──────────────────────────────────────────────────────────┘
```

### Key Decisions Made for Stability & Simplicity

- **Compute Plane is treated as the highest freeze risk** on low-spec machines → always leaves ≥ 1 core free and is under continuous throttle control.
- **Hashrate splitting** is an advanced opt-in feature only (default off).
- **NUMA support** is auto-detected and activated only when multi-node hardware is present.

## Current Status

This repository contains a complete, compilable architectural foundation:

- Full module layout
- Configuration system
- Hardware auto-profiling
- Anti-freeze watchdog
- Multi-pool manager skeleton with health scoring
- Strict wallet validation using the official `monero` crate
- Placeholder RandomX bridge ready for FFI integration

**Next required step for real hashrate**: integrate `librandomx` via bindgen + safe RAII wrappers (the bridge module is already prepared for this).

## Building

```bash
git clone https://github.com/abrahamdaud/xmr-adaptive-miner.git
cd xmr-adaptive-miner
cp config.example.toml config.toml
# edit config.toml with your wallet address and preferred pools
cargo build --release
```

## Safety & Philosophy

- The program never asks for, stores, or handles private keys / seed phrases.
- Sensitive data is zeroized on drop where applicable.
- The design prioritizes system responsiveness over maximum theoretical hashrate on shared machines.

## License

MIT
