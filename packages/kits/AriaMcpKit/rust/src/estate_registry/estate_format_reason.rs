//! `estate_format_reason`: the text of a classifier refusal.

use genius_locus_kit::estate_format::EstateFormatError;

pub(super) fn estate_format_reason(error: &EstateFormatError) -> String {
    match error {
        EstateFormatError::Storage(reason) => reason.clone(),
        other => other.to_string(),
    }
}
