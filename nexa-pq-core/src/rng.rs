use rand_core::{RngCore, OsRng};
use crate::error::NexaError;

/// A cryptographically secure random number generator abstraction.
/// NEXA-PQ mandates the use of OS-backed entropy sources.
pub struct SecureRng;

impl SecureRng {
    /// Fills the buffer with cryptographically secure random bytes.
    /// Panics if the OS entropy source is unavailable, following a "fail-closed" strategy.
    pub fn fill(dest: &mut [u8]) {
        if let Err(e) = OsRng.try_fill_bytes(dest) {
            panic!("CRITICAL: OS Entropy source failed: {}", e);
        }
    }

    /// Returns a 32-byte random seed.
    pub fn seed() -> [u8; 32] {
        let mut buf = [0u8; 32];
        Self::fill(&mut buf);
        buf
    }
}
