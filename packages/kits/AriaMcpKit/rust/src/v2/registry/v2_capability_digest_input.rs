use std::collections::BTreeSet;

use serde_json::Value;

/// Stable material for the cross-port capability digest.
#[derive(Debug, Clone, PartialEq)]
pub struct V2CapabilityDigestInput {
    pub build_id: String,
    pub visible_features: BTreeSet<String>,
    pub visible_lanes: BTreeSet<String>,
    pub operations: Vec<Value>,
}
