use pqc_dilithium::{keypair, sign, verify, PUBLICKEYBYTES, SECRETKEYBYTES, SIGNATUREBYTES};
use zeroize::{Zeroize, ZeroizeOnDrop};
use serde::{Serialize, Deserialize};
use crate::error::{NexaError, Result};

#[derive(Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
pub struct DilithiumKeypair {
    pub public_key: [u8; PUBLICKEYBYTES],
    pub secret_key: [u8; SECRETKEYBYTES],
}

#[derive(Serialize, Deserialize)]
pub struct DilithiumSignature {
    pub data: [u8; SIGNATUREBYTES],
}

impl DilithiumKeypair {
    pub fn generate() -> Self {
        let (public_key, secret_key) = keypair();
        Self { public_key, secret_key }
    }

    pub fn sign(&self, message: &[u8]) -> DilithiumSignature {
        let signature = sign(message, &self.secret_key);
        DilithiumSignature { data: signature }
    }

    pub fn verify(&self, message: &[u8], sig: &DilithiumSignature) -> Result<()> {
        if verify(&sig.data, message, &self.public_key) {
            Ok(())
        } else {
            Err(NexaError::VerificationFailed)
        }
    }
}
