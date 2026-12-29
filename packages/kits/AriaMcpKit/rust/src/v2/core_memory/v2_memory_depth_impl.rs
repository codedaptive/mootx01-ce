use crate::v2::codec::V2DecodeResult;

use super::unsupported_value::unsupported_value;
use super::v2_memory_depth::V2MemoryDepth;

impl V2MemoryDepth {
    pub(super) fn decode(value: Option<&str>) -> V2DecodeResult<Self> {
        match value.unwrap_or("full") {
            "subject" => Ok(Self::Subject),
            "distilled" => Ok(Self::Distilled),
            "skim" => Ok(Self::Skim),
            "full" => Ok(Self::Full),
            other => Err(unsupported_value("depth", other, &["subject", "distilled", "skim", "full"])),
        }
    }
}
