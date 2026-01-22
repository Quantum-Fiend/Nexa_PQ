use x25519_dalek::{StaticSecret, PublicKey};
use crate::kem::KyberKeypair;
use crate::rng::SecureRng;
use serde::{Serialize, Deserialize};
use crate::error::Result;

#[derive(Serialize, Deserialize)]
pub struct HybridKeypair {
    pub kyber: KyberKeypair,
    pub x25519_secret: [u8; 32],
    pub x25519_public: [u8; 32],
}

impl HybridKeypair {
    pub fn generate() -> Self {
        let kyber = KyberKeypair::generate();
        let mut x_secret_bytes = [0u8; 32];
        SecureRng::fill(&mut x_secret_bytes);
        let x_secret = StaticSecret::from(x_secret_bytes);
        let x_public = PublicKey::from(&x_secret);
        
        Self {
            kyber,
            x25519_secret: x_secret.to_bytes(),
            x25519_public: x_public.to_bytes(),
        }
    }

    /// Hybrid encapsulation: Returns (KyberCiphertext, X25519Public, CombinedSharedSecret)
    pub fn encapsulate(&self) -> Result<(crate::kem::KyberCiphertext, [u8; 32], Vec<u8>)> {
        let (kyber_ct, kyber_ss) = self.kyber.encapsulate()?;
        
        let mut ephemeral_secret_bytes = [0u8; 32];
        SecureRng::fill(&mut ephemeral_secret_bytes);
        let ephemeral_secret = StaticSecret::from(ephemeral_secret_bytes);
        let ephemeral_public = PublicKey::from(&ephemeral_secret);
        
        let peer_public = PublicKey::from(self.x25519_public);
        let shared_secret = ephemeral_secret.diffie_hellman(&peer_public);
        
        // Combine secrets: SS = Kyber_SS || X25519_SS
        let mut combined_ss = Vec::with_capacity(kyber_ss.len() + 32);
        combined_ss.extend_from_slice(&kyber_ss);
        combined_ss.extend_from_slice(shared_secret.as_bytes());
        
        Ok((kyber_ct, ephemeral_public.to_bytes(), combined_ss))
    }
}
