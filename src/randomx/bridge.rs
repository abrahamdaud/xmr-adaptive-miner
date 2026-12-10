//! Safe Rust boundary around the RandomX C library (`librandomx`).
//!
//! # Design Contract
//!
//! - **All `unsafe` code lives only in this module.**
//! - Dataset and cache lifetimes are managed by RAII (`Drop`).
//! - Light Mode vs Fast Mode is decided by the hardware profiler, never by the user at runtime.
//! - Epoch / seed changes must never leak memory; the `Drop` implementation is the guarantee.
//!
//! # Current State
//!
//! This is a complete *contract* and placeholder. The real FFI (via `bindgen` + `librandomx`)
//! will replace the body of `new` and `hash` without changing any call sites in the rest of the crate.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum RandomXError {
    #[error("Failed to initialise RandomX VM or allocate dataset/cache")]
    InitFailed,
    #[error("Unsupported RandomX flags or configuration")]
    Unsupported,
    #[error("Out of memory while allocating RandomX structures")]
    OutOfMemory,
}

/// Opaque handle to a RandomX virtual machine.
///
/// In the finished implementation this struct will contain:
/// - `*mut randomx_vm`
/// - optionally `*mut randomx_dataset` (Fast Mode) or `*mut randomx_cache` (Light Mode)
/// - the flags that were used at creation time
pub struct RandomXVm {
    light_mode: bool,
    // Future fields (commented until FFI is linked):
    // vm: *mut randomx_vm,
    // dataset: Option<*mut randomx_dataset>,
    // cache: Option<*mut randomx_cache>,
}

impl RandomXVm {
    /// Create a new VM instance.
    ///
    /// `light_mode = true` selects the small cache suitable for machines with limited RAM.
    /// The hardware profiler is the only component allowed to decide this value.
    pub fn new(light_mode: bool) -> Result<Self, RandomXError> {
        // ---------------------------------------------------------------
        // Real implementation outline (to be filled when librandomx is linked):
        //
        // 1. Determine flags (RANDOMX_FLAG_JIT | RANDOMX_FLAG_HARD_AES | …)
        // 2. If light_mode:
        //      alloc cache → init cache with seed → create VM with cache
        //    else:
        //      alloc dataset → init dataset → create VM with dataset
        // 3. Store the raw pointers inside Self
        // 4. Return Ok(Self { … })
        // ---------------------------------------------------------------

        // Placeholder that keeps the rest of the architecture compiling
        // and testable today.
        Ok(Self { light_mode })
    }

    /// Calculate a RandomX hash of the given input.
    ///
    /// Real implementation will call `randomx_calculate_hash`.
    pub fn hash(&self, _input: &[u8]) -> [u8; 32] {
        // Placeholder — returns a deterministic zero hash so the program
        // can be built, run, and have its control flow verified without
        // requiring the native library yet.
        [0u8; 32]
    }

    pub fn is_light_mode(&self) -> bool {
        self.light_mode
    }
}

impl Drop for RandomXVm {
    fn drop(&mut self) {
        // ---------------------------------------------------------------
        // Critical RAII guarantee:
        //
        // if let Some(ds) = self.dataset {
        //     unsafe { randomx_release_dataset(ds); }
        // }
        // if let Some(c) = self.cache {
        //     unsafe { randomx_release_cache(c); }
        // }
        // unsafe { randomx_destroy_vm(self.vm); }
        //
        // This is what prevents memory leaks when the seed/epoch changes
        // or when the miner is shut down.
        // ---------------------------------------------------------------
    }
}

// Safety notes for future FFI implementers:
// - randomx_vm is not Send/Sync by default; we will need careful design
//   if we ever want to move VMs between threads (we currently do not).
// - Each worker thread owns exactly one RandomXVm for its entire lifetime.
