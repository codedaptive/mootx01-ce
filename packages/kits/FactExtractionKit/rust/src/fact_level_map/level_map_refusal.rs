use crate::FactExtractionError;

/// The refusal of a map that does not read, parse or validate. Swift: `FactLevelMap.refusal`.
pub fn level_map_refusal() -> FactExtractionError {
    FactExtractionError::InvalidRequest("invalid finder level map".into())
}
