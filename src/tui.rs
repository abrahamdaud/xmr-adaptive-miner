//! Non-blocking Terminal User Interface.
//!
//! Lives entirely inside the Control Plane so it can never starve
//! the Compute Plane workers.
//!
//! Planned features (next iteration):
//! - Live hashrate graph
//! - Per-core temperature (when sensors are available)
//! - Pool health score table
//! - Quick keys: [P] Pause, [M] Switch mode, [S] Force pool switch

// The module is intentionally kept minimal for now.
// The important architectural decision is already made:
// TUI code must never run on the same threads as RandomX hashing.
