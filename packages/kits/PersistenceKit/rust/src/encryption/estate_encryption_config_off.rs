use super::{EncryptionMode, EstateEncryptionConfig};

impl EstateEncryptionConfig {
    pub fn off() -> Self {
        EstateEncryptionConfig {
            mode: EncryptionMode::Off,
            key_identifier: None,
            key: None,
        }
    }
}
