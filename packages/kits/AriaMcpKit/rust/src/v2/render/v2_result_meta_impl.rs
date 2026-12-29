//! The constructor of `V2ResultMeta` and its envelope `meta` value.
use serde_json::{json, Value};

use crate::v2::operation::V2OperationEffect;

use super::V2ResultMeta;

impl V2ResultMeta {
    pub fn incomplete(
        build_id: impl Into<String>,
        capability_digest: impl Into<String>,
        effect: V2OperationEffect,
    ) -> Self {
        Self {
            build_id: build_id.into(),
            capability_digest: capability_digest.into(),
            effect,
            completeness: "incomplete".to_owned(),
        }
    }

    pub(super) fn as_value(&self) -> Value {
        json!({
            "build_id": self.build_id,
            "capability_digest": self.capability_digest,
            "effect": self.effect,
            "completeness": self.completeness,
        })
    }
}
