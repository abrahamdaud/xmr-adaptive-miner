pub mod bridge;

use crate::anti_freeze::MinerControlState;
use crate::hardware::{HardwareProfile, Profile};
use crate::pool::manager::Job;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tokio::sync::broadcast;
use tracing::{info, warn};

/// Launch the Compute Plane workers.
///
/// Each worker is a native OS thread. The Control Plane never runs hashing code;
/// it only writes the shared `throttle_delay_us` value that workers respect.
pub fn spawn_workers(
    profile: HardwareProfile,
    control: Arc<MinerControlState>,
    _job_rx: broadcast::Receiver<Job>,
) -> anyhow::Result<Vec<thread::JoinHandle<()>>> {
    let mut handles = Vec::with_capacity(profile.recommended_threads);
    let light_mode = matches!(profile.profile, Profile::Light);

    info!(
        "Spawning {} compute workers | profile={:?} | light_mode={}",
        profile.recommended_threads, profile.profile, light_mode
    );

    for i in 0..profile.recommended_threads {
        let ctrl = Arc::clone(&control);

        let handle = thread::Builder::new()
            .name(format!("rx-worker-{}", i))
            .spawn(move || {
                // -------------------------------------------------------
                // Core affinity (prepared, currently commented)
                // -------------------------------------------------------
                // let core_ids = core_affinity::get_core_ids().unwrap_or_default();
                // if let Some(id) = core_ids.get(i) {
                //     core_affinity::set_for_current(*id);
                // }

                // Create the RandomX VM for this thread.
                // Failure here is fatal for the individual worker but does not
                // take down the rest of the process.
                let vm = match bridge::RandomXVm::new(light_mode) {
                    Ok(vm) => vm,
                    Err(e) => {
                        warn!("Worker {} failed to create RandomX VM: {}", i, e);
                        return;
                    }
                };

                info!("Worker {} ready (light_mode={})", i, vm.is_light_mode());

                // Main hash loop
                while ctrl.running.load(std::sync::atomic::Ordering::Relaxed) {
                    // Future:
                    // 1. Receive a Job from the broadcast channel
                    // 2. Call vm.hash(&job.blob)
                    // 3. Check against target and submit share if valid

                    // Respect the live throttle written by the anti-freeze watchdog.
                    // This is the primary mechanism that prevents system freeze.
                    let delay_us = ctrl.throttle_delay_us.load(std::sync::atomic::Ordering::Relaxed);
                    if delay_us > 0 {
                        thread::sleep(Duration::from_micros(delay_us));
                    }

                    // Placeholder work so the control flow can be observed today.
                    // Replace with real vm.hash(...) once FFI is complete.
                    let _ = vm.hash(&[0u8; 76]); // typical blob size placeholder
                    thread::sleep(Duration::from_millis(5));
                }

                info!("Worker {} shut down cleanly", i);
            })?;

        handles.push(handle);
    }

    // Record how many workers we actually started
    control.active_threads.store(
        handles.len() as u64,
        std::sync::atomic::Ordering::Relaxed,
    );

    Ok(handles)
}
