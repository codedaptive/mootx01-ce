//! Strict decoding of the monitoring write request.
use serving_lib::JsonValue;
use crate::v2::codec::{required_bool, strict_object, V2DecodeResult};

use super::V2MonitoringSetRequest;

impl V2MonitoringSetRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["enabled"])?;
        Ok(Self {
            enabled: required_bool(object, "enabled")?,
        })
    }
}
