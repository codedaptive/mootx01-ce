use serde::Serialize;
use uuid::Uuid;

use super::serialize_uuid::serialize_uuid;
use super::v2_fetch_reference::V2FetchReference;
use super::v2_placement::V2Placement;
use super::v2_tunnel_row::V2TunnelRow;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct V2Memory {
    #[serde(serialize_with = "serialize_uuid")]
    pub memory_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")] pub subject: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")] pub distilled: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")] pub skim: Option<crate::recall_skim::RecallSkim>,
    #[serde(skip_serializing_if = "Option::is_none")] pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")] pub placement: Option<V2Placement>,
    #[serde(skip_serializing_if = "Option::is_none")] pub filed_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")] pub event_time: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")] pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")] pub trust: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")] pub sensitivity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")] pub exportability: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")] pub confirmation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")] pub lineage_id: Option<String>,
    /// Active linked tunnels for depth:full. `None` for depth:subject and
    /// depth:distilled — set to None by `project_depth` so those projections
    /// carry no tunnels key at all. `Some([])` for depth:full with no linked
    /// tunnels — the key is always present at full depth.
    /// `skip_serializing_if = "Option::is_none"` ensures the key is absent
    /// for non-full depths and present (even as []) at full depth.
    #[serde(skip_serializing_if = "Option::is_none")] pub tunnels: Option<Vec<V2TunnelRow>>,
    pub fetch: V2FetchReference,
}
