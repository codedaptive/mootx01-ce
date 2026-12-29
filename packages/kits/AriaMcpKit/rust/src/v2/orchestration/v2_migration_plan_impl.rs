//! The argument decoder of one `V2MigrationPlan`.
use serving_lib::JsonValue;
use crate::v2::codec::{optional_string, required_string, strict_object, V2DecodeResult};

use super::V2MigrationPlan;

impl V2MigrationPlan {
    /// Decode one plan; error paths are relative to the plan, and the caller
    /// re-roots them under `$.plans[i]`.
    pub(super) fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, [
            "name", "room", "latticeCode", "embeddingModelID", "sensitivity",
        ])?;
        Ok(Self {
            name: required_string(object, "name")?.to_owned(),
            room: required_string(object, "room")?.to_owned(),
            lattice_code: required_string(object, "latticeCode")?.to_owned(),
            embedding_model_id: required_string(object, "embeddingModelID")?.to_owned(),
            sensitivity: optional_string(object, "sensitivity")?.map(str::to_owned),
        })
    }
}
