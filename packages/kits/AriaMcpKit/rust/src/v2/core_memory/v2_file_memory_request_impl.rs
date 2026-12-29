use locus_kit::drawer_store::subject_length;

use serving_lib::JsonValue;
use crate::v2::codec::{optional_bool, optional_string, optional_uuid, required_string, strict_object, V2DecodeResult, V2InvalidArgument};

use super::nonempty::nonempty;
use super::request_limits::SUBJECT_LENGTH_CONTRACT;
use super::v2_content_kind::V2ContentKind;
use super::v2_exportability::V2Exportability;
use super::v2_file_memory_request::V2FileMemoryRequest;
use super::v2_sensitivity::V2Sensitivity;

impl V2FileMemoryRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["content", "subject", "location", "wing", "sensitivity", "exportability", "kind", "event_time", "impatient", "estate_id"])?;
        // Decode order: content, subject, location,
        // wing, sensitivity, exportability, kind, event_time, impatient, estate.
        let content = nonempty(required_string(object, "content")?, "content")?.to_owned();
        let subject = required_string(object, "subject")?.trim().to_owned();
        if subject.is_empty() || subject_length(&subject) > SUBJECT_LENGTH_CONTRACT {
            return Err(V2InvalidArgument::new("$.subject", "exceeds the subject length contract")
                .correction(format!("provide at most {SUBJECT_LENGTH_CONTRACT} grapheme clusters")));
        }
        let location = nonempty(required_string(object, "location")?, "location")?.to_owned();
        let wing = optional_string(object, "wing")?.map(str::to_owned);
        let sensitivity = optional_string(object, "sensitivity")?
            .map(|value| V2Sensitivity::parse(value, "sensitivity")).transpose()?;
        let exportability = optional_string(object, "exportability")?
            .map(|value| V2Exportability::parse(value, "exportability")).transpose()?;
        let kind = optional_string(object, "kind")?.map(|value| V2ContentKind::parse(value, "kind")).transpose()?;
        // Validated at decode against the ARIA accept set (zone required,
        // offset applied, fractional seconds allowed), the same parser the
        // estate adapter converts it with.
        let event_time = optional_string(object, "event_time")?.map(str::to_owned);
        if event_time.as_deref().is_some_and(|raw| crate::v2::knowledge_journal::rfc3339_millis(raw, true).is_none()) {
            return Err(V2InvalidArgument::new("$.event_time", "Argument 'event_time' must be an ISO-8601 instant."));
        }
        let impatient = optional_bool(object, "impatient")?.unwrap_or(false);
        Ok(Self {
            estate_id: optional_uuid(object, "estate_id")?, content, subject, location,
            wing, sensitivity, exportability, kind, event_time, impatient,
        })
    }
}
