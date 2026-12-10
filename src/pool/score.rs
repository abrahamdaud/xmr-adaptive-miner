/// Live statistics used to rank pools.
#[derive(Debug, Clone, Default)]
pub struct PoolStats {
    pub latency_ms: u64,
    pub accepted: u64,
    pub rejected: u64,
    pub priority: u8,
}

impl PoolStats {
    /// Higher score means the pool is currently more desirable.
    /// Formula balances latency, accept ratio and configured priority.
    pub fn health_score(&self) -> f64 {
        let total = (self.accepted + self.rejected).max(1) as f64;
        let accept_ratio = (self.accepted as f64) / total;
        let latency = self.latency_ms.max(1) as f64;
        let priority_factor = 1.0 / (self.priority.max(1) as f64);

        (1000.0 / latency) * accept_ratio * priority_factor
    }
}
