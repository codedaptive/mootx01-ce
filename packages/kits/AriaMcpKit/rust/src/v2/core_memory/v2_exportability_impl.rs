use crate::v2::codec::V2DecodeResult;

use super::unsupported_value::unsupported_value;
use super::v2_exportability::V2Exportability;

impl V2Exportability {
    pub(super) fn parse(value: &str, key: &str) -> V2DecodeResult<Self> {
        match value {
            "private" => Ok(Self::Private),
            "public" => Ok(Self::Public),
            _ => Err(unsupported_value(key, value, &["private", "public"])),
        }
    }
}
