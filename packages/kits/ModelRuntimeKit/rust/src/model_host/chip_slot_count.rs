use serde::{Deserialize, Serialize};

/// Free slots per chip, each 0 through `SLOTS_PER_CHIP`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChipSlotCount {
    /// Free Neural Engine slots.
    pub neural_engine: u8,
    /// Free GPU slots.
    pub gpu: u8,
    /// Free CPU slots.
    pub cpu: u8,
}
