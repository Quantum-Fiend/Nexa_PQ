use pqc_kyber::{keypair, encapsulate, decapsulate, PUBLICKEYBYTES, SECRETKEYBYTES, CIPHERTEXTBYTES, SHAREDSECRETBYTES};
use zeroize::{Zeroize, ZeroizeOnDrop};
use serde::{Serialize, Deserialize};
use crate::error::{NexaError, Result};

#[derive(Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
pub struct KyberKeypair {
    pub public_key: [u8; PUBLICKEYBYTES],
    pub secret_key: [u8; SECRETKEYBYTES],
}

#[derive(Serialize, Deserialize)]
pub struct KyberCiphertext {
    pub data: [u8; CIPHERTEXTBYTES],
}

impl KyberKeypair {
    pub fn generate() -> Self {
        let mut rng = rand::thread_rng();
        let (public_key, secret_key) = keypair(&mut rng);
        Self { public_key, secret_key }
    }

    pub fn encapsulate(&self) -> Result<(KyberCiphertext, [u8; SHAREDSECRETBYTES])> {
        let mut rng = rand::thread_rng();
        let (ciphertext, shared_secret) = encapsulate(&self.public_key, &mut rng)
            .map_err(|e| NexaError::KyberError(format!("{:?}", e)))?;
        Ok((KyberCiphertext { data: ciphertext }, shared_secret))
    }

    pub fn decapsulate(&self, ct: &KyberCiphertext) -> Result<[u8; SHAREDSECRETBYTES]> {
        let shared_secret = decapsulate(&ct.data, &self.secret_key)
            .map_err(|e| NexaError::KyberError(format!("{:?}", e)))?;
        Ok(shared_secret)
    }
}
