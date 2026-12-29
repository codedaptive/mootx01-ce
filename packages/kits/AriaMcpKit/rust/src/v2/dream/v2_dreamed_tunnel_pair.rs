use serde::Serialize;

/// One dreamed tunnel endpoint pair on the `moot_dream` wire. The source is
/// NeuronKit's canonical smaller endpoint, the target the other.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2DreamedTunnelPair {
    pub source_drawer_id: String,
    pub target_drawer_id: String,
}
