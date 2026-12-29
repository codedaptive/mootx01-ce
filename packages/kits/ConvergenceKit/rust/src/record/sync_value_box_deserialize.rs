use serde::de::DeserializeSeed;
use serde::Deserialize;
use super::sync_value_box::SyncValueBox;
use super::sync_value_box_seed::SyncValueBoxSeed;

impl<'de> Deserialize<'de> for SyncValueBox {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        SyncValueBoxSeed { array_depth: 0 }.deserialize(d)
    }
}
