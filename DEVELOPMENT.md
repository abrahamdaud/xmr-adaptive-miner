# Development Notes — XMR Adaptive Miner

This document records the architectural decisions and the remaining work required to turn the current foundation into a fully functional miner.

## Why the Three-Plane Design Exists

RandomX is deliberately memory-hard and cache-sensitive. On a machine that is also used for browsing, coding, or daily work, unrestricted hashing quickly starves the operating system of L3 cache and free RAM. The result is a system that feels frozen even though the miner itself is still running.

By isolating:

- **Control Plane** (async, high-priority, responsive)
- **Compute Plane** (native threads, pinned, throttleable)
- **RandomX Bridge** (all unsafe code confined here)

we gain the ability to protect system responsiveness without abandoning performance on dedicated hardware.

## Current Completeness

| Component                    | Status          | Notes |
|-----------------------------|-----------------|-------|
| Hardware auto-profiling     | Complete        | Light / Fast / Maximal |
| Anti-freeze watchdog        | Complete        | Proportional throttle |
| Wallet validation           | Complete        | Uses official `monero` crate |
| Multi-pool configuration    | Complete        | Scoring formula ready |
| Pool connection & failover  | Skeleton        | Needs real Stratum client |
| RandomX VM + dataset        | Bridge ready    | Needs `librandomx` FFI |
| Core affinity pinning       | Prepared        | One-liner left in worker |
| TUI                         | Placeholder     | Design decision already made |
| Huge pages / MSR            | Documented      | Platform-specific next |

## Next Concrete Steps (in recommended order)

1. **Add `librandomx` via a `build.rs` + bindgen**
   - The bridge module (`src/randomx/bridge.rs`) is already written as the only place unsafe code is allowed.
   - Once the C library is linked, replace the placeholder `hash()` method.

2. **Implement a minimal Stratum V1 client**
   - Connect to the highest-priority pool.
   - Keep 1–2 warm standby connections.
   - Feed jobs into the existing `broadcast` channel.

3. **Wire core affinity**
   - Inside each worker thread, call `core_affinity::set_for_current` using the physical core list.

4. **Optional advanced features**
   - Hashrate splitting (already present in config, currently ignored).
   - Full TUI with live graphs.
   - Automatic huge-page allocation on Linux.

## Design Invariants (do not break these)

- The Compute Plane must never block the Control Plane.
- Wallet validation must succeed before any worker is started.
- The anti-freeze watchdog is the only component allowed to write `throttle_delay_us`.
- No private keys or seed phrases may ever enter the process.

## Building the current foundation

```bash
cargo build --release
```

The binary will start, validate the wallet, detect hardware, spawn the watchdog and worker threads, then wait for Ctrl-C. It does not yet produce real RandomX hashes — that is the next milestone.
