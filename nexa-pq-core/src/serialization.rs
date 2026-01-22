use serde::{Serialize, Deserialize};
use crate::error::{NexaError, Result};

pub const NEXA_VERSION_1: u8 = 0x01;
pub const NEXA_MAGIC: [u8; 4] = *b"NPQ!";

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NexaContainer<T> {
    pub magic: [u8; 4],
    pub version: u8,
    pub payload: T,
}

impl<T: Serialize + for<'a> Deserialize<'a>> NexaContainer<T> {
    pub fn wrap(payload: T) -> Self {
        Self {
            magic: NEXA_MAGIC,
            version: NEXA_VERSION_1,
            payload,
        }
    }

    pub fn serialize(&self) -> Result<Vec<u8>> {
        bincode::serialize(self).map_err(Into::into)
    }

    pub fn deserialize(data: &[u8]) -> Result<T> {
        let container: Self = bincode::deserialize(data)?;
        if container.magic != NEXA_MAGIC {
            return Err(NexaError::InvalidKey);
        }
        if container.version != NEXA_VERSION_1 {
            return Err(NexaError::InvalidKey);
        }
        Ok(container.payload)
    }
}
