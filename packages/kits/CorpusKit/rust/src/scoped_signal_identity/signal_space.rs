// signal_space.rs: `SignalSpace`, the description of one stored signal space.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignalSpace {
    pub model_id: String,
    pub generation: String,
    pub representation_id: String,
    pub dimensions: i64,
    pub preparation_id: String,
}

impl SignalSpace {
    pub fn new(model_id: impl Into<String>, generation: impl Into<String>, representation_id: impl Into<String>,
        dimensions: i64, preparation_id: impl Into<String>) -> Self {
        Self { model_id: model_id.into(), generation: generation.into(), representation_id: representation_id.into(),
            dimensions, preparation_id: preparation_id.into() }
    }
}
