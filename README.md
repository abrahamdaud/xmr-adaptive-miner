# XMR Adaptive Miner

**Adaptive Monero (RandomX) miner architecture written in Rust.**

Built for real-world stability: from 4 GB laptops that must remain usable, to dedicated multi-socket servers that should extract maximum hashrate.

## Design Goals

- **Zero-freeze behaviour** on shared machines
- Automatic hardware profiling (Light / Fast / Maximal)
- Continuous anti-freeze controller
- Multi-pool support with health scoring and seamless failover
- Cryptographically strict wallet validation before any work starts
- Clean separation into three isolated planes

## Architecture

```
Control & Telemetry Plane (tokio async)
    ├─ network / Stratum
    ├─ pool health & scoring
    ├─ sensors + anti-freeze watchdog
    └─ TUI / CLI

Compute Plane (native OS threads)
    ├─ one worker per recommended thread
    ├─ optional core affinity
    └─ respects live throttle from watchdog

RandomX Engine Bridge (safe FFI boundary)
    ├─ all unsafe code confined here
    ├─ RAII dataset / cache lifetime
    └─ Light Mode vs Fast Mode
```

## Key Decisions

| Decision                        | Choice                          | Reason |
|--------------------------------|---------------------------------|--------|
| Most freeze-prone plane        | Compute Plane                   | RandomX is memory- and cache-hard |
| Hashrate splitting             | Advanced option only (default off) | Keeps the common path simple |
| NUMA support                   | Auto-detect, enable only if present | Avoids complexity for desktop users |
| Wallet validation              | Mandatory before any worker starts | Prevents permanent loss of rewards |

## Current Status

The repository contains a complete, compilable architectural foundation.

- Hardware detection and profile selection — done
- Anti-freeze watchdog with proportional control — done
- Strict wallet validation (official `monero` crate) — done
- Multi-pool configuration + scoring formula — done
- Worker lifecycle and throttle integration — done
- RandomX bridge contract (ready for FFI) — done

**What is still required for real hashrate:**

1. Link `librandomx` and implement the bodies inside `src/randomx/bridge.rs`
2. Implement a Stratum V1 client that feeds the existing job channel
3. (Optional) core affinity, huge pages, full TUI

See [DEVELOPMENT.md](DEVELOPMENT.md) for the detailed roadmap.

## Quick Start (architecture verification)

```bash
git clone https://github.com/abrahamdaud/xmr-adaptive-miner.git
cd xmr-adaptive-miner
cp config.example.toml config.toml
# edit the wallet address
cargo run --release
```

The binary will:

1. Validate the wallet address
2. Detect hardware and choose a profile
3. Start the anti-freeze watchdog
4. Spawn the configured number of worker threads
5. Wait for Ctrl-C and shut down cleanly

It does **not** yet produce real RandomX hashes — that is the next milestone.

## Safety

- Never requests, stores, or handles private keys or seed phrases
- Sensitive buffers are designed to be zeroized on drop
- The anti-freeze controller prioritises system responsiveness over theoretical maximum hashrate on shared machines

## License

MIT
