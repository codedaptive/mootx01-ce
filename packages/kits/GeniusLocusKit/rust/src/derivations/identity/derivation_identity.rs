// derivation_identity.rs: digests, canonical JSON and result ids of derivations.

use serde::Serialize;
use serde_json::{Map, Value};

use crate::derivations::DerivationStoreError;

use super::swift_number_text;

pub struct DerivationIdentity;

impl DerivationIdentity {
    pub fn content_digest(text: &str) -> String { Self::raw_digest(text.as_bytes()) }
    pub fn raw_digest(bytes: &[u8]) -> String {
        substrate_kernel::sha256::hash(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
    }
    pub fn digest(namespace: &str, canonical_data: &[u8]) -> String {
        let mut preimage = format!("{namespace}\n").into_bytes();
        preimage.extend_from_slice(canonical_data);
        Self::raw_digest(&preimage)
    }
    pub fn canonical_data<T: Serialize>(value: &T) -> Result<Vec<u8>, DerivationStoreError> {
        let value = serde_json::to_value(value).map_err(|e| DerivationStoreError::Invalid(e.to_string()))?;
        serde_json::to_vec(&Self::sorted(value)).map_err(|e| DerivationStoreError::Invalid(e.to_string()))
    }
    /// `canonical_data` with every real number in the form Swift's
    /// `JSONEncoder` writes it (`swift_number_text`), so a document holding
    /// floats has one byte form. The `fdc-score.v2` artifact is written and re-encoded
    /// through this; `canonical_data` keeps serde_json's form for the documents it carries.
    /// Integers are unchanged. A non-finite number becomes `null` (serde_json
    /// never hands one to the formatter), so callers encode only finite,
    /// validated scores.
    pub fn canonical_data_swift_numbers<T: Serialize>(value: &T) -> Result<Vec<u8>, DerivationStoreError> {
        let value = serde_json::to_value(value).map_err(|e| DerivationStoreError::Invalid(e.to_string()))?;
        let mut bytes = Vec::new();
        let mut serializer = serde_json::Serializer::with_formatter(&mut bytes, SwiftNumberFormatter);
        Self::sorted(value).serialize(&mut serializer).map_err(|e| DerivationStoreError::Invalid(e.to_string()))?;
        Ok(bytes)
    }
    fn sorted(value: Value) -> Value {
        match value {
            Value::Object(object) => {
                let mut pairs: Vec<_> = object.into_iter().collect();
                pairs.sort_by(|a,b| a.0.cmp(&b.0));
                let mut sorted = Map::new();
                for (key, value) in pairs { sorted.insert(key, Self::sorted(value)); }
                Value::Object(sorted)
            }
            Value::Array(values) => Value::Array(values.into_iter().map(Self::sorted).collect()),
            other => other,
        }
    }
    pub fn result_id(digest: &str) -> Result<String, DerivationStoreError> {
        if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
            return Err(DerivationStoreError::Invalid("invalid SHA-256 digest".into()));
        }
        let hash = substrate_kernel::sha256::hash(format!("moot.derivation-result-id.v1\n{digest}").as_bytes());
        let mut bytes = [0u8; 16]; bytes.copy_from_slice(&hash[..16]);
        bytes[6] = (bytes[6] & 0x0f) | 0x50;
        bytes[8] = (bytes[8] & 0x3f) | 0x80;
        Ok(uuid::Uuid::from_bytes(bytes).to_string())
    }
}

/// serde_json's compact output with the `swift_number_text` number form
/// for every `f64`. Integers keep serde_json's form.
struct SwiftNumberFormatter;
impl serde_json::ser::Formatter for SwiftNumberFormatter {
    fn write_f64<W: ?Sized + std::io::Write>(&mut self, writer: &mut W, value: f64) -> std::io::Result<()> {
        writer.write_all(swift_number_text(value)?.as_bytes())
    }
}
