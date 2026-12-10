use super::score::PoolStats;
use crate::config::PoolsConfig;
use std::sync::Arc;
use tokio::sync::broadcast;

/// Placeholder for a received mining job from a pool.
#[derive(Clone, Debug)]
pub struct Job {
    pub id: String,
    // blob, target, seed_hash, etc. would go here
}

pub struct PoolManager {
    // In full implementation: active + standby connections, scoring loop
    job_tx: broadcast::Sender<Job>,
}

impl PoolManager {
    pub async fn new(cfg: PoolsConfig) -> anyhow::Result<Self> {
        let (job_tx, _) = broadcast::channel(32);

        // TODO: open TCP/TLS connections to all nodes,
        // keep 1 active + 2-3 warm standbys,
        // continuously update latency & reject stats,
        // perform zero-downtime failover.

        // Hashrate splitting remains an advanced option (cfg.split)
        // and is disabled by default for simplicity.

        Ok(Self { job_tx })
    }

    pub fn job_receiver(&self) -> broadcast::Receiver<Job> {
        self.job_tx.subscribe()
    }
}
