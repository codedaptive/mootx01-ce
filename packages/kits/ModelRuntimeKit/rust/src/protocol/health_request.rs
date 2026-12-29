use serde::{Deserialize, Serialize};

/// `health`: no work; the answer carries only `slots` and `loadState`
/// (`ChipSlotCount` and `ModelLoadStatus`). Encodes as `{}`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthRequest {}
