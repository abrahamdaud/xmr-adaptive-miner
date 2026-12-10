use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use sysinfo::System;
use tracing::{warn, debug};

#[derive(Clone)]
pub struct AntiFreezeConfig {
    pub enabled: bool,
    pub check_interval_ms: u64,
    pub critical_ram_mb: u64,
    pub thermal_limit_c: f32,
}

pub struct MinerControlState {
    pub running: AtomicBool,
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

/// Control-plane watchdog that continuously protects system responsiveness.
pub async fn run_watchdog(
    state: Arc<MinerControlState>,
    cfg: AntiFreezeConfig,
    _profile: crate::hardware::HardwareProfile,
) {
    if !cfg.enabled {
        return;
    }

    let mut sys = System::new_all();
    let interval = Duration::from_millis(cfg.check_interval_ms);

    loop {
        if !state.running.load(Ordering::Relaxed) {
            break;
        }

        sys.refresh_cpu_usage();
        sys.refresh_memory();

        let free_mb = sys.available_memory() / (1024 * 1024);
        let global_cpu = sys.global_cpu_usage();

        // Simple but effective proportional control
        if free_mb < cfg.critical_ram_mb || global_cpu > 95.0 {
            let current = state.throttle_delay_us.load(Ordering::Relaxed);
            let next = (current + 300).min(15_000);
            state.throttle_delay_us.store(next, Ordering::Relaxed);
            warn!("Anti-freeze engaged: free_ram={} MB, cpu={:.1}%, delay={} µs", free_mb, global_cpu, next);
        } else {
            // Gradual recovery
            let current = state.throttle_delay_us.load(Ordering::Relaxed);
            state.throttle_delay_us.store(current.saturating_sub(80), Ordering::Relaxed);
            debug!("System healthy, throttle reduced");
        }

        tokio::time::sleep(interval).await;
    }
}
