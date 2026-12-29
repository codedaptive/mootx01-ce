use crate::v2::codec::V2DecodeResult;

use super::unsupported_value::unsupported_value;
use super::v2_content_kind::V2ContentKind;

impl V2ContentKind {
    pub(super) fn parse(value: &str, key: &str) -> V2DecodeResult<Self> {
        match value {
            "prose" => Ok(Self::Prose), "code" => Ok(Self::Code), "transcript" => Ok(Self::Transcript),
            "list" => Ok(Self::List), "structured_json" => Ok(Self::StructuredJson),
            "image_caption" => Ok(Self::ImageCaption),
            _ => Err(unsupported_value(
                key, value, &["prose", "code", "transcript", "list", "structured_json", "image_caption"],
            )),
        }
    }
}
