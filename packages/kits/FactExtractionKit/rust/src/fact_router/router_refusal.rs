use crate::FactExtractionError;

pub(super) fn router_refusal() -> FactExtractionError {
    FactExtractionError::InvalidRequest("invalid finder router".into())
}
