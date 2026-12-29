use uuid::Uuid;

use super::v2_placement::V2Placement;
use super::v2_sensitivity::V2Sensitivity;

/// What a filing stored: the drawer's id and placement, and the tier and
/// event time (epoch milliseconds) read off the stored drawer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2FiledMemory { pub memory_id: Uuid, pub placement: V2Placement, pub sensitivity: V2Sensitivity, pub event_time_millis: i64 }
