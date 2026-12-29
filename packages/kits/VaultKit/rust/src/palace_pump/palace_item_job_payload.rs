use crate::palace_pump_mapping;
use serde::{Deserialize, Serialize};

/// The checkpoint-job payload for a four-noun [`PalaceItem`]: the fully-built
/// MemPalace call plus the noun and source id the drain needs to parse the
/// assigned id and verify.
///
/// [`PalaceItem`]: crate::palace_item::PalaceItem
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PalaceItemJobPayload {
    /// The noun, so the drain picks the right assigned-id key and verify tool.
    pub noun: crate::palace_item::PalaceNoun,
    /// The source row id (checkpoint/result key).
    pub source_id: String,
    /// The source body (envelope stripped), for round-trip verify comparison.
    pub body: String,
    /// The fully-built MemPalace call.
    pub call: palace_pump_mapping::PalaceCall,
}
