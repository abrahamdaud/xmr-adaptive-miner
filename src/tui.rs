//! Non-blocking Terminal UI using ratatui.
//! Shows live hashrate, per-core temperature (when available),
//! pool health scores, and quick keys: [P]ause, [M]ode, [S]witch pool.

// Full implementation left for next iteration.
// The important design point is that the TUI lives entirely in the
// Control Plane and never blocks the Compute Plane.
