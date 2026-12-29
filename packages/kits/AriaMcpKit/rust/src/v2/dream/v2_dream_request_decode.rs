use serving_lib::JsonValue;
use crate::v2::codec::{optional_string, optional_uuid, strict_object, V2DecodeResult};

use super::V2DreamRequest;

impl V2DreamRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["estate_id", "now", "associates"])?;
        // Validation order: the estate, then now, then associates.
        let estate_id = optional_uuid(object, "estate_id")?;
        let now_millis = if let Some(s) = optional_string(object, "now")? {
            // A caller instant: the ARIA accept set with fractions, offset
            // applied (`knowledge_journal::rfc3339_millis`).
            let epoch = crate::v2::knowledge_journal::rfc3339_millis(s, true).ok_or_else(|| {
                crate::v2::codec::V2InvalidArgument::new("now", "Argument 'now' must be a valid ISO 8601 date-time string.")
                    .correction("Provide 'now' in the format YYYY-MM-DDTHH:MM:SSZ.")
            })?;
            Some(epoch)
        } else {
            None
        };
        // Normalise first, then validate. "OFF", "ALL", and "RECENT" are accepted
        // alongside their lowercase forms; any other value is refused with -32602
        // before the lower engine is reached, so no sweep runs on an unknown mode.
        let associates = if let Some(raw) = optional_string(object, "associates")? {
            let normalised = raw.to_lowercase();
            if normalised != "off" && normalised != "all" && normalised != "recent" {
                return Err(crate::v2::codec::V2InvalidArgument::new(
                    "associates",
                    "Argument 'associates' must be \"off\", \"all\", or \"recent\".",
                )
                .allowed(["off".to_owned(), "all".to_owned(), "recent".to_owned()])
                .correction(
                    "Use \"recent\" (default) for the 50-item cadence, \"all\" for a full-estate pass, or \"off\" to skip.",
                ));
            }
            Some(normalised)
        } else {
            None
        };
        Ok(Self {
            estate_id,
            now_millis,
            associates,
        })
    }
}
