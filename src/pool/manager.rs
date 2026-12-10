use crate::config::PoolsConfig;
use super::score::PoolStats;
use std::collections::HashMap;
use tokio::sync::broadcast;
use tracing::info;

/// A mining job received from a pool (placeholder structure).
#[derive(Debug, Clone)]
pub struct Job {
    pub id: String,
    pub blob: Vec<u8>,
    pub target: u64,
    // seed_hash, height, etc. would be added in full implementation
}

pub struct PoolManager {
    job_tx: broadcast::Sender<Job>,
    // In a complete version this would hold active + standby connections
    // and a background task that continuously updates PoolStats.
    _stats: HashMap<String, PoolStats>,
}

impl PoolManager {
    pub async fn new(cfg: PoolsConfig) -> anyhow::Result<Self> {
        let (job_tx, _) = broadcast::channel::<Job>(64);

        info!("Configured pools:");
        for node in &cfg.nodes {
            info!("  - {} ({}) tls={} priority={}", node.name, node.url, node.tls, node.priority);
        }

        // Hashrate splitting remains disabled by default.
        // Enabling it requires the advanced `split` section in config.toml.

        // Future work:
        // 1. Open TCP/TLS connections to all nodes
        // 2. Keep 1 active + 2–3 warm standbys
        // 3. Continuously measure latency & reject rate
        // 4. Perform seamless failover when primary degrades

        Ok(Self {
            job_tx,
            _stats: HashMap::new(),
        })
    }

    pub fn job_receiver(&self) -> broadcast::Receiver<Job> {
        self.job_tx.subscribe()
    }
}
