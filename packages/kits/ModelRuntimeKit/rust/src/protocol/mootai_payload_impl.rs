use serde::de::DeserializeOwned;
use serde::Serialize;
use super::MootAIPayload;

impl MootAIPayload {
    /// `value` as its JSON text, the payload's whole content.
    pub fn encoding<T: Serialize>(value: &T) -> Result<Self, String> {
        serde_json::value::to_raw_value(value).map(Self).map_err(|error| format!("encode payload JSON: {error}"))
    }

    /// The payload's text decoded as `T`.
    pub fn decode<T: DeserializeOwned>(&self) -> Result<T, String> {
        serde_json::from_str(self.0.get()).map_err(|error| format!("decode payload JSON: {error}"))
    }

    /// The payload's JSON text.
    pub fn as_str(&self) -> &str {
        self.0.get()
    }
}
