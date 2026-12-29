//! `CompactEdge`'s `Serialize`: the variable-length flat array.

use serde::{Serialize, Serializer, ser::SerializeSeq};

use super::compact_edge::CompactEdge;

impl Serialize for CompactEdge {
    /// Serialize a variable-length flat array. This keeps derived edges at the
    /// original four fields and charges timestamp bytes only to explicit edges.
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let len = if self.dead.is_some() { 6 } else if self.born.is_some() { 5 } else { 4 };
        let mut seq = s.serialize_seq(Some(len))?;
        seq.serialize_element(&self.si)?;
        seq.serialize_element(&self.ti)?;
        seq.serialize_element(&self.w)?;
        seq.serialize_element(&self.et)?;
        if self.born.is_some() || self.dead.is_some() {
            seq.serialize_element(&self.born)?;
        }
        if let Some(dead) = self.dead {
            seq.serialize_element(&dead)?;
        }
        seq.end()
    }
}
