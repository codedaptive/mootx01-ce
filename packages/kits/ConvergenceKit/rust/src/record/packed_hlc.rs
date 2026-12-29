use serde::{Deserialize, Serialize};
use substrate_types::hlc::HLC;

/// Codable wrapper for HLC. Stable across encoders.
/// JSON contract: camelCase field names.
///
/// Ordering is lexicographic by (physical_time, logical_count, node_id), the
/// declaration order that `derive(Ord)` compares.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackedHLC {
    pub physical_time: i64,
    pub logical_count: i32,
    /// Serializes as "nodeID" (the wire key), not "nodeId".
    #[serde(rename = "nodeID")]
    pub node_id: i32,
}

impl From<HLC> for PackedHLC {
    fn from(h: HLC) -> Self {
        PackedHLC {
            physical_time: h.physical_time,
            logical_count: h.logical_count,
            node_id: h.node_id,
        }
    }
}

impl From<PackedHLC> for HLC {
    fn from(p: PackedHLC) -> Self {
        HLC {
            physical_time: p.physical_time,
            logical_count: p.logical_count,
            node_id: p.node_id,
        }
    }
}
