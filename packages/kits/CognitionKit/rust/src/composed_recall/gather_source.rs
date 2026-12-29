//! One gather source of a composed recall.

use locus_kit::tunnel::TunnelReadDirection;
use locus_kit::tunnel_operational::TunnelKind;
use serde::{Deserialize, Serialize};

use super::{read_direction_raw, tunnel_kinds_raw};

// MARK: - Configuration

/// One gather source. Serialized as
/// `{"search":{"door":…,"query":…,"limit":…}}` (`query` omitted when `None`)
/// or `{"chain":{"anchorIDs":[…],"kinds":[raw…],"direction":"incoming","depth":…}}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GatherSource {
    /// An existing recall door, run as one GLK recall (`UnionBest`,
    /// `MatrixAware`) with `door` as the request's door name, `query` (the
    /// configuration's query when `None`) as its text, and `limit` hits. Its
    /// hit ids are taken as a set; their rank is not kept.
    Search {
        door: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        query: Option<String>,
        limit: i64,
    },
    /// The ids `chain_walk` reaches from `anchor_ids` along active tunnels of
    /// `kinds` in `direction`, to `depth` steps (anchors excluded).
    Chain {
        #[serde(rename = "anchorIDs")]
        anchor_ids: Vec<String>,
        #[serde(with = "tunnel_kinds_raw")]
        kinds: Vec<TunnelKind>,
        #[serde(with = "read_direction_raw")]
        direction: TunnelReadDirection,
        depth: i64,
    },
}
