use pqc_kyber::{PUBLICKEYBYTES as KYBER_PK, SECRETKEYBYTES as KYBER_SK, CIPHERTEXTBYTES, SHAREDSECRETBYTES};
use pqc_dilithium::{PUBLICKEYBYTES as DILITHIUM_PK, SECRETKEYBYTES as DILITHIUM_SK, SIGNATUREBYTES};
use zeroize::{Zeroize, ZeroizeOnDrop};
use serde::{Serialize, Deserialize};
use crate::error::{NexaError, Result};

pub mod kem;
pub mod sig;
pub mod error;
pub mod rng;
pub mod serialization;
pub mod hybrid;

pub use error::NexaError;
pub use kem::{KyberKeypair, KyberCiphertext};
pub use sig::{DilithiumKeypair, DilithiumSignature};
pub use rng::SecureRng;
pub use serialization::NexaContainer;

/// Common trait for cryptographic zeroization
pub use zeroize::Zeroize;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kyber_flow() {
        let keys = KyberKeypair::generate();
        let (ct, ss1) = keys.encapsulate().unwrap();
        let ss2 = keys.decapsulate(&ct).unwrap();
        assert_eq!(ss1, ss2);
    }

    #[test]
    fn test_dilithium_flow() {
        let keys = DilithiumKeypair::generate();
        let msg = b"Nexu-PQ test message";
        let sig = keys.sign(msg);
        keys.verify(msg, &sig).unwrap();
    }
}
