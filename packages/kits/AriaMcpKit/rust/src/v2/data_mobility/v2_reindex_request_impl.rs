//! `impl V2ReindexRequest`: decode.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_string, optional_uuid, strict_object, V2DecodeResult, V2InvalidArgument};

use super::V2ReindexRequest;

impl V2ReindexRequest {
    /// Decode order: the three values are read, then checked.
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let o = strict_object(value, ["estate_id", "scope", "wing_id", "lanes"])?;
        let scope = optional_string(o, "scope")?.unwrap_or("estate");
        let lanes = optional_string(o, "lanes")?.unwrap_or("all");
        let wing_id = optional_uuid(o, "wing_id")?;
        if !["estate", "wing"].contains(&scope) { return Err(V2InvalidArgument::new("$.scope", "scope must be estate or wing.")); }
        if !["all", "dense"].contains(&lanes) { return Err(V2InvalidArgument::new("$.lanes", "lanes must be all or dense.")); }
        if (scope == "wing") != wing_id.is_some() { return Err(V2InvalidArgument::new("$.wing_id", "wing_id is required exactly when scope is wing.")); }
        Ok(Self { estate_id: optional_uuid(o, "estate_id")?, scope: scope.into(), wing_id, lanes: lanes.into() })
    }
}
