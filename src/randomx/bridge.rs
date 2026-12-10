//! Safe Rust abstraction over librandomx.
//!
//! Real implementation will use bindgen + RAII wrappers so that
//! dataset / cache lifetime is managed by Drop and never leaks
//! across epoch changes.

// Placeholder for now.
pub struct RandomXVm {
    // inner: *mut randomx_vm
}

impl RandomXVm {
    pub fn new(_light_mode: bool) -> anyhow::Result<Self> {
        // TODO: call randomx_create_vm, allocate dataset or cache
        Ok(Self {})
    }

    pub fn hash(&self, _input: &[u8]) -> [u8; 32] {
        // TODO: randomx_calculate_hash
        [0u8; 32]
    }
}

impl Drop for RandomXVm {
    fn drop(&mut self) {
        // TODO: randomx_destroy_vm + free dataset
    }
}
