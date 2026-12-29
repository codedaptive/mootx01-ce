// EstateManifestEncryption: the at-rest posture recorded in the manifest.

use serde::Deserialize;
use serde::Serialize;

/// At-rest encryption posture recorded in the manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EstateManifestEncryption {
    Encrypted,
    Plaintext,
    /// Encryption off: the estate stores in clear and has no key.
    Off,
}
