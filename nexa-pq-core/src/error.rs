use thiserror::Error;

#[derive(Error, Debug)]
pub enum NexaError {
    #[error("Kyber error: {0}")]
    KyberError(String),

    #[error("Dilithium error: {0}")]
    DilithiumError(String),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] bincode::Error),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Invalid key size or format")]
    InvalidKey,

    #[error("Verification failed")]
    VerificationFailed,
}

pub type Result<T> = std::result::Result<T, NexaError>;
