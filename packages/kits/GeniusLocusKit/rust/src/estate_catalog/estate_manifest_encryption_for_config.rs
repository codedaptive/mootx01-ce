use persistence_kit::EncryptionMode;
use persistence_kit::EstateEncryptionConfig;

use super::EstateManifestEncryption;

impl EstateManifestEncryption {
    /// The manifest word for the config an open used, so the manifest and the
    /// open share one source: `Off` gives `Off` (word off), `Plaintext` gives
    /// `Plaintext`, and `RowEncryption` and `FullDatabase` give `Encrypted`.
    /// An off open never records plaintext, since the two words differ in
    /// what a later open may do with a key.
    pub fn for_config(config: &EstateEncryptionConfig) -> Self {
        match config.mode {
            EncryptionMode::Off => Self::Off,
            EncryptionMode::Plaintext => Self::Plaintext,
            EncryptionMode::RowEncryption | EncryptionMode::FullDatabase => Self::Encrypted,
        }
    }
}
