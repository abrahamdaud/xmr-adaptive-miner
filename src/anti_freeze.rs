use crate::config::AntiFreezeConfig;
use crate::hardware::HardwareProfile;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use sysinfo::System;
use tracing::{debug, warn};

/// Shared state between the Control Plane watchdog and the Compute Plane workers.
pub struct MinerControlState {
    pub running: AtomicBool,
    /// Microseconds of intentional yield inserted between hashes.
    /// Higher value = more system responsiveness, lower hashrate.
    pub throttle_delay_us: AtomicU64,
    pub active_threads: AtomicU64,
}

impl MinerControlState {
    pub fn new() -> Self {
        Self {
            running: AtomicBool::new(true),
            throttle_delay_us: AtomicU64::new(0),
            active_threads: AtomicU64::new(0),
        }
    }
}

/// Continuous watchdog that lives in the Control Plane.
/// It never blocks the Compute Plane; it only writes the shared throttle value.
pub async fn run_watchdog(
    state: Arc<MinerControlState>,
    cfg: AntiFreezeConfig,
    _profile: HardwareProfile,
) {
    if !cfg.enabled {
        return;
    }

    let mut sys = System::new();
    let interval = Duration::from_millis(cfg.check_interval_ms.max(200));

    loop {
        if !state.running.load(Ordering::Relaxed) {
            break;
        }

        sys.refresh_cpu_usage();
        sys.refresh_memory();

        let free_mb = sys.available_memory() / (1024 * 1024);
        let cpu = sys.global_cpu_usage();

        // Proportional control: increase delay when resources are tight
        if free_mb < cfg.critical_ram_mb || cpu > 94.0 {
            let current = state.throttle_delay_us.load(Ordering::Relaxed);
            let next = (current + 250).min(12_000); // cap at 12 ms
            state.throttle_delay_us.store(next, Ordering::Relaxed);
            warn!(
                "Anti-freeze active — free_ram={} MB, cpu={:.1}%, throttle={} µs",
                free_mb, cpu, next
            );
        } else {
            // Slow recovery toward full speed
            let current = state.throttle_delay_us.load(Ordering::Relaxed);
            if current > 0 {
                state.throttle_delay_us.store(current.saturating_sub(60), Ordering::Relaxed);
                debug!("Resources recovered, reducing throttle");
            }
        }

        tokio::time::sleep(interval).await;
    }
}
