//! Safe Rust boundary around the RandomX C library (`librandomx`).
//!
//! Design goals:
//! - All unsafe code is confined to this module
//! - Dataset / cache lifetime is managed by RAII (Drop)
//! - Epoch / seed changes never leak memory
//! - Light Mode vs Fast Mode is chosen by the hardware profiler

use thiserror::Error;

#[derive(Debug, Error)]
pub enum RandomXError {
    #[error("Failed to initialise RandomX VM")]
    InitFailed,
    #[error("Unsupported configuration")]
    Unsupported,
}

/// Opaque handle to a RandomX virtual machine.
/// In the real implementation this will hold a `*mut randomx_vm`
/// and optionally a dataset or cache pointer.
pub struct RandomXVm {
    light_mode: bool,
    // inner: *mut randomx_vm,
    // dataset: Option<*mut randomx_dataset>,
}

impl RandomXVm {
    /// Create a new VM instance.
    /// `light_mode = true` uses the small cache (suitable for low-RAM devices).
    pub fn new(light_mode: bool) -> Result<Self, RandomXError> {
        // TODO: call randomx_alloc_cache / randomx_alloc_dataset
        //       then randomx_create_vm
        // For now we only record the mode so the rest of the architecture can compile.
        Ok(Self { light_mode })
    }

    /// Calculate a RandomX hash.
    /// Real implementation will call `randomx_calculate_hash`.
    pub fn hash(&self, _input: &[u8]) -> [u8; 32] {
        // Placeholder — returns zeros so the program can be built and tested
        // without linking librandomx yet.
        [0u8; 32]
    }

    pub fn is_light_mode(&self) -> bool {
        self.light_mode
    }
}

impl Drop for RandomXVm {
    fn drop(&mut self) {
        // TODO:
        // if let Some(ds) = self.dataset { randomx_release_dataset(ds); }
        // randomx_destroy_vm(self.inner);
        // This is the critical RAII guarantee that prevents memory leaks
        // across epoch changes.
    }
}
