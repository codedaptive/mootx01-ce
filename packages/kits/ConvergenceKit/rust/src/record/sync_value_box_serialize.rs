use serde::Serialize;
use super::sync_value_box::SyncValueBox;
use super::sync_value_box_max_array_depth::SYNC_VALUE_BOX_MAX_ARRAY_DEPTH;
use super::sync_value_box_raw::SyncValueBoxRaw;

impl Serialize for SyncValueBox {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        // Depth cap: refuse to encode arrays nested deeper than the maximum.
        // A local bug that produces deep nesting should fail loudly at encode
        // rather than ship a payload that peers will reject on decode.
        let depth = self.array_nesting_depth();
        if depth > SYNC_VALUE_BOX_MAX_ARRAY_DEPTH {
            return Err(serde::ser::Error::custom(format!(
                "SyncValueBox array nesting depth {} exceeds maximum {}. \
                 LocusKit usage is ≤2; depth >{} is adversarial or corrupt input.",
                depth, SYNC_VALUE_BOX_MAX_ARRAY_DEPTH, SYNC_VALUE_BOX_MAX_ARRAY_DEPTH
            )));
        }
        SyncValueBoxRaw::from(self.clone()).serialize(s)
    }
}
