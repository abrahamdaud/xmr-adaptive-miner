pub mod bridge;

use crate::anti_freeze::MinerControlState;
use crate::hardware::HardwareProfile;
use crate::pool::manager::Job;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tokio::sync::broadcast;
use tracing::info;

/// Launch the Compute Plane.
/// Each worker is a native OS thread that can be pinned to a physical core.
pub fn spawn_workers(
    profile: HardwareProfile,
    control: Arc<MinerControlState>,
    _job_rx: broadcast::Receiver<Job>,
) -> anyhow::Result<Vec<thread::JoinHandle<()>>> {
    let mut handles = Vec::with_capacity(profile.recommended_threads);

    for i in 0..profile.recommended_threads {
        let ctrl = Arc::clone(&control);
        let light_mode = matches!(profile.profile, crate::hardware::Profile::Light);

        let handle = thread::Builder::new()
            .name(format!("rx-worker-{}", i))
            .spawn(move || {
                // In a full build we would call core_affinity here
                // to pin this thread to a specific physical core.

                info!("Worker {} started (light_mode={})", i, light_mode);

                // Create a RandomX VM instance for this thread
                // (currently a stub — real FFI comes next)
                let _vm = match bridge::RandomXVm::new(light_mode) {
                    Ok(vm) => vm,
                    Err(e) => {
                        eprintln!("Worker {} failed to create VM: {}", i, e);
                        return;
                    }
                };

                while ctrl.running.load(std::sync::atomic::Ordering::Relaxed) {
                    // 1. Obtain a job from the channel (when implemented)
                    // 2. Perform RandomX hash
                    // 3. Submit share if it meets target

                    // Respect the live throttle value written by the anti-freeze watchdog
                    let delay_us = ctrl.throttle_delay_us.load(std::sync::atomic::Ordering::Relaxed);
                    if delay_us > 0 {
                        thread::sleep(Duration::from_micros(delay_us));
                    }

                    // Placeholder for actual hash work
                    thread::sleep(Duration::from_millis(8));
                }

                info!("Worker {} exiting", i);
            })?;

        handles.push(handle);
    }

    Ok(handles)
}
