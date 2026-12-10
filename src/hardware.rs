use serde::{Deserialize, Serialize};
use sysinfo::System;
use tracing::info;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Profile {
    Light,    // ≤ 4 GB or small L3 → RandomX Light Mode
    Fast,     // 8–16 GB typical desktop
    Maximal,  // ≥ 32 GB + optional NUMA
}

#[derive(Debug, Clone)]
pub struct HardwareProfile {
    pub profile: Profile,
    pub physical_cores: usize,
    pub recommended_threads: usize,
    pub use_huge_pages: bool,
    pub numa_nodes: usize,
}

pub fn detect_and_profile(cfg: &crate::config::HardwareConfig) -> anyhow::Result<HardwareProfile> {
    let mut sys = System::new_all();
    sys.refresh_all();

    let total_ram_gb = sys.total_memory() as f64 / (1024.0 * 1024.0 * 1024.0);
    let available_ram_gb = sys.available_memory() as f64 / (1024.0 * 1024.0 * 1024.0);
    let physical = num_cpus::get_physical();
    // sysinfo does not expose L3 size portably yet — we approximate
    // In production we would use raw CPUID or /sys/devices/system/cpu

    let profile = if total_ram_gb <= 4.5 || available_ram_gb < 2.5 {
        Profile::Light
    } else if total_ram_gb >= 28.0 {
        Profile::Maximal
    } else {
        Profile::Fast
    };

    // Always leave at least one core free for OS + Control Plane
    let leave = cfg.leave_cores_free.max(1);
    let recommended = physical.saturating_sub(leave).max(1);

    // NUMA: simple detection (Linux)
    let numa_nodes = detect_numa_nodes();

    let use_huge = matches!(profile, Profile::Fast | Profile::Maximal);

    info!(
        "Hardware detection: RAM={:.1} GB, physical_cores={}, profile={:?}, threads={}",
        total_ram_gb, physical, profile, recommended
    );

    Ok(HardwareProfile {
        profile,
        physical_cores: physical,
        recommended_threads: recommended,
        use_huge_pages: use_huge,
        numa_nodes,
    })
}

fn detect_numa_nodes() -> usize {
    // Minimal portable check; full topology later
    #[cfg(target_os = "linux")]
    {
        if std::path::Path::new("/sys/devices/system/node").exists() {
            // count node* directories roughly
            return std::fs::read_dir("/sys/devices/system/node")
                .map(|d| d.filter_map(|e| e.ok()).filter(|e| e.file_name().to_string_lossy().starts_with("node")).count())
                .unwrap_or(1);
        }
    }
    1
}
