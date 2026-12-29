// impl DeserializeSeed for ExtSeed: refuses a value past MAX_EXTENSION_PATH.

use serde::de::{self, DeserializeSeed, Deserializer};
use serde_json::Value;

use super::{ExtSeed, MAX_EXTENSION_PATH};

impl<'de> DeserializeSeed<'de> for ExtSeed {
    type Value = Value;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        if self.path > MAX_EXTENSION_PATH {
            return Err(de::Error::custom(format!(
                "extension value nested deeper than {MAX_EXTENSION_PATH}")));
        }
        d.deserialize_any(self)
    }
}
