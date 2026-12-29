use serde::Serialize;

/// A single tunnel edge attached to a depth:full memory record.
///
/// `far_endpoint_id` is absent when the far side terminates at a room rather
/// than a specific drawer. Serialised with
/// `skip_serializing_if = "Option::is_none"` on `far_endpoint_id` so the key
/// is absent rather than null.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct V2TunnelRow {
    pub tunnel_id: String,
    pub kind: String,
    pub lifecycle: String,
    #[serde(skip_serializing_if = "Option::is_none")] pub far_endpoint_id: Option<String>,
}
