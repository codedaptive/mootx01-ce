// impl RawObject: parse and member lookup.

use serde_json::value::RawValue;

use super::RawObject;

impl RawObject {
    /// Parse `text` as an object, refusing anything else.
    pub(crate) fn parse(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// Parse the whole job file.
    pub(crate) fn parse_slice(bytes: &[u8]) -> Result<Self, serde_json::Error> {
        serde_json::from_slice(bytes)
    }

    /// The member `key`, if present.
    pub(crate) fn get(&self, key: &str) -> Option<&RawValue> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_ref())
    }
}
