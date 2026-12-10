pub mod bridge;

use crate::anti_freeze::MinerControlState;
use crate::hardware::HardwareProfile;
use crate::pool::manager::Job;
use std::sync::Arc;
use tokio::sync::broadcast;

/// Spawn the Compute Plane workers.
/// Currently a stub — real RandomX FFI + huge-page allocation comes next.
pub fn spawn_workers(
    profile: HardwareProfile,
    control: Arc<MinerControlState>,
    _job_rx: broadcast::Receiver<Job>,
) -> anyhow::Result<Vec<std::thread::JoinHandle<()>>> {
    let mut handles = Vec::new();

    for i in 0..profile.recommended_threads {
        let ctrl = Arc::clone(&control);
        let handle = std::thread::Builder::new()
            .name(format!("rx-worker-{}", i))
            .spawn(move || {
                // Pin to a physical core (core_affinity)
                // In real code: core_affinity::set_for_current(...)

                while ctrl.running.load(std::sync::atomic::Ordering::Relaxed) {
                    // 1. Receive job
                    // 2. Call RandomX hash via safe bridge
                    // 3. Respect throttle_delay_us from anti-freeze
                    let delay = ctrl.throttle_delay_us.load(std::sync::atomic::Ordering::Relaxed);
                    if delay > 0 {
                        std::thread::sleep(std::time::Duration::from_micros(delay));
                    }
                    // placeholder work
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
            })?;
        handles.push(handle);
    }

    Ok(handles)
}
