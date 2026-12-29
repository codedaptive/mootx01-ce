use serde::de::{DeserializeSeed, SeqAccess, Visitor};
use std::fmt;
use super::sync_value_box::SyncValueBox;
use super::sync_value_box_seed::SyncValueBoxSeed;

pub(super) struct SyncValueArraySeed {
    pub(super) array_depth: u8,
}

impl<'de> DeserializeSeed<'de> for SyncValueArraySeed {
    type Value = Vec<SyncValueBox>;

    fn deserialize<D: serde::Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        d.deserialize_seq(self)
    }
}

impl<'de> Visitor<'de> for SyncValueArraySeed {
    type Value = Vec<SyncValueBox>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a sequence")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element_seed(SyncValueBoxSeed {
            array_depth: self.array_depth,
        })? {
            items.push(item);
        }
        Ok(items)
    }
}
