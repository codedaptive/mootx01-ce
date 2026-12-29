//! The canonical value layout of `V2CapabilityDigestInput`.
use serde_json::{json, Value};

use super::V2CapabilityDigestInput;

impl V2CapabilityDigestInput {
    /// Deterministic value layout of the digest input.
    pub fn canonical_material(&self) -> Value {
        json!({
            "build_id": self.build_id,
            "visible_features": self.visible_features,
            "visible_lanes": self.visible_lanes,
            "operations": self.operations,
        })
    }
}
