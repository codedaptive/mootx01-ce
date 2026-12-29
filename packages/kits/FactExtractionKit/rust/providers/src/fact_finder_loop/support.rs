//! What several steps of the loop share: the score map, scalar offsets and the score count check.
use fact_extraction_kit::FactExtractionError;
use std::collections::BTreeMap;

/// One window's score per kind; a kind it does not name scores 0.0.
pub(super) type Scores = BTreeMap<String, f64>;

/// The byte offset of every scalar offset of `text`, through `text.len()`.
pub(super) fn byte_offsets(text: &str) -> Vec<usize> {
    text.char_indices().map(|(offset, _)| offset).chain([text.len()]).collect()
}

/// One map per window asked, else the count refusal.
pub(super) fn checked(scores: Vec<Scores>, asked: usize) -> Result<Vec<Scores>, FactExtractionError> {
    if scores.len() == asked {
        Ok(scores)
    } else {
        Err(FactExtractionError::InvalidRequest("finder loop scores differ from the windows asked".into()))
    }
}
