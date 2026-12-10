use crate::config::AntiFreezeConfig;
use crate::hardware::HardwareProfile;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use sysinfo::System;
use tracing::{debug, warn};

/// Shared state between the Control Plane watchdog and every Compute Plane worker.
///
/// Only the watchdog is allowed to write `throttle_delay_us`.
/// Workers only read it.
pub struct MinerControlState {
    pub running: AtomicBool,
    /// Microseconds of intentional yield inserted between hashes.
    /// 0 = full speed. Higher values trade hashrate for system responsiveness.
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

/// Continuous watchdog that lives exclusively in the Control Plane.
///
/// It never performs hashing work. Its only job is to observe system health
/// and adjust the shared throttle value that workers respect.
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

        // Simple proportional controller.
        // When resources become scarce we increase the delay;
        // when they recover we slowly reduce it.
        if free_mb < cfg.critical_ram_mb || cpu > 94.0 {
            let current = state.throttle_delay_us.load(Ordering::Relaxed);
            let next = (current + 250).min(12_000); // hard cap at 12 ms
            state.throttle_delay_us.store(next, Ordering::Relaxed);
            warn!(
                "Anti-freeze engaged — free_ram={} MB, cpu={:.1}%, throttle={} µs",
                free_mb, cpu, next
            );
        } else {
            let current = state.throttle_delay_us.load(Ordering::Relaxed);
            if current > 0 {
                let next = current.saturating_sub(60);
                state.throttle_delay_us.store(next, Ordering::Relaxed);
                if next == 0 {
                    debug!("System fully recovered — throttle cleared");
                }
            }
        }

        tokio::time::sleep(interval).await;
    }
}
