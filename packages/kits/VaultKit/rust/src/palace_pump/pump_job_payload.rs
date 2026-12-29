use crate::palace_pump_mapping::PalaceDrawerArgs;
use serde::{Deserialize, Serialize};

/// The checkpoint-job payload for one note: the fully-built `add_drawer`
/// arguments. The envelope is already folded into `content`, so a resumed drain
/// needs nothing but this.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PumpJobPayload {
    pub wing: String,
    pub room: String,
    pub content: String,
    pub source_file: String,
    pub added_by: String,
}

impl PumpJobPayload {
    pub(super) fn from_args(args: &PalaceDrawerArgs) -> Self {
        Self {
            wing: args.wing.clone(),
            room: args.room.clone(),
            content: args.content.clone(),
            source_file: args.source_file.clone(),
            added_by: args.added_by.clone(),
        }
    }
}
