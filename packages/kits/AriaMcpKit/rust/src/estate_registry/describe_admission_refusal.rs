//! `describe_admission_refusal`: the text of a coordinator admission refusal.

use uuid::Uuid;

pub(super) fn describe_admission_refusal(error: &genius_locus_kit::GeniusLocusKitError) -> String {
    match error {
        genius_locus_kit::GeniusLocusKitError::DuplicateEstate { estate_uuid } => format!(
            "estate {} is already served; an estate is served once",
            Uuid::from_bytes(*estate_uuid).hyphenated()
        ),
        other => other.to_string(),
    }
}
