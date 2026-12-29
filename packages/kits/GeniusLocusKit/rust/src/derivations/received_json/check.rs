//! `check`: refuses received bytes under rules 1 to 6.

use super::{dictionary_positions, identifier_positions, integer_positions, number_positions, text_positions, Document};
use super::position::{Kind, Position};
use super::structural_refusal::structural_refusal;

fn refusal(reason: &str) -> serde_json::Error {
    <serde_json::Error as serde::de::Error>::custom(format!("received JSON {reason}"))
}

/// Refuses `bytes` under rules 1 to 6 for `document`.
pub(crate) fn check(bytes: &[u8], document: Document) -> serde_json::Result<()> {
    let positions: Vec<Position> = [(dictionary_positions(document), Kind::Dictionary),
        (identifier_positions(document), Kind::Identifier), (integer_positions(document), Kind::Integer),
        (text_positions(document), Kind::Text), (number_positions(document), Kind::Number)]
        .into_iter().flat_map(|(list, kind)| list.into_iter().map(move |steps| Position { steps, kind })).collect();
    if let Some(reason) = structural_refusal(bytes, &positions) { return Err(refusal(&reason)); }
    if fact_extraction_kit::json_has_duplicate_keys(bytes) { return Err(refusal("names a key twice")); }
    Ok(())
}
