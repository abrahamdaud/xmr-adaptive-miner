#[derive(Debug, Clone)]
pub struct PoolStats {
    pub latency_ms: u64,
    pub accepted: u64,
    pub rejected: u64,
    pub priority: u8,
}

impl PoolStats {
    /// Higher score = better pool to use right now.
    pub fn health_score(&self) -> f64 {
        let total = (self.accepted + self.rejected).max(1) as f64;
        let accept_ratio = self.accepted as f64 / total;
        let lat = self.latency_ms.max(1) as f64;
        (1000.0 / lat) * accept_ratio * (1.0 / self.priority.max(1) as f64)
    }
}
