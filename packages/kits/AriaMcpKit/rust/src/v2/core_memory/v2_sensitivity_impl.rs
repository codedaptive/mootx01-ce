use crate::v2::codec::V2DecodeResult;

use super::unsupported_value::unsupported_value;
use super::v2_sensitivity::V2Sensitivity;

impl V2Sensitivity {
    pub(super) fn parse(value: &str, key: &str) -> V2DecodeResult<Self> {
        match value {
            "normal" => Ok(Self::Normal),
            "elevated" => Ok(Self::Elevated),
            "restricted" => Ok(Self::Restricted),
            "secret" => Ok(Self::Secret),
            _ => Err(unsupported_value(key, value, &["normal", "elevated", "restricted", "secret"])),
        }
    }
}
