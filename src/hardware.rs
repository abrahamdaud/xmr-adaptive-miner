use crate::config::HardwareConfig;
use serde::{Deserialize, Serialize};
use sysinfo::System;
use tracing::info;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Profile {
    /// Low RAM or very limited L3 → RandomX Light Mode (small cache)
    Light,
    /// Typical desktop / laptop (8–24 GB)
    Fast,
    /// High-end or server class (≥ 28–32 GB) + optional NUMA
    Maximal,
}

#[derive(Debug, Clone)]
pub struct HardwareProfile {
    pub profile: Profile,
    pub physical_cores: usize,
    pub recommended_threads: usize,
    pub use_huge_pages: bool,
    pub numa_nodes: usize,
}

/// Detect hardware characteristics and choose the safest high-performance profile.
pub fn detect_and_profile(cfg: &HardwareConfig) -> anyhow::Result<HardwareProfile> {
    let mut sys = System::new_all();
    sys.refresh_memory();
    sys.refresh_cpu_all();

    let total_ram_gb = sys.total_memory() as f64 / (1024.0 * 1024.0 * 1024.0);
    let available_ram_gb = sys.available_memory() as f64 / (1024.0 * 1024.0 * 1024.0);
    let physical = num_cpus::get_physical();

    // Conservative thresholds chosen for real-world stability
    let profile = if total_ram_gb <= 4.8 || available_ram_gb < 2.2 {
        Profile::Light
    } else if total_ram_gb >= 28.0 {
        Profile::Maximal
    } else {
        Profile::Fast
    };

    // Always protect the OS and Control Plane
    let leave = cfg.leave_cores_free.max(1);
    let recommended = physical.saturating_sub(leave).max(1);

    let numa_nodes = detect_numa_nodes();
    let use_huge_pages = matches!(profile, Profile::Fast | Profile::Maximal);

    info!(
        "Detected: total_ram={:.1} GiB, available={:.1} GiB, physical_cores={}, numa_nodes={}",
        total_ram_gb, available_ram_gb, physical, numa_nodes
    );

    Ok(HardwareProfile {
        profile,
        physical_cores: physical,
        recommended_threads: recommended,
        use_huge_pages,
        numa_nodes,
    })
}

fn detect_numa_nodes() -> usize {
    #[cfg(target_os = "linux")]
    {
        if let Ok(entries) = std::fs::read_dir("/sys/devices/system/node") {
            let count = entries
                .filter_map(|e| e.ok())
                .filter(|e| {
                    e.file_name()
                        .to_string_lossy()
                        .starts_with("node")
                })
                .count();
            if count > 0 {
                return count;
            }
        }
    }
    1
}
