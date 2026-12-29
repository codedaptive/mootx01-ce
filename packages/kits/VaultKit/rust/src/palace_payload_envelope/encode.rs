use super::markers::{CLOSE_MARKER, OPEN_MARKER_PREFIX};
use super::{EnvelopeDecodeError, PalaceEnvelopePayload, FORMAT_VERSION};

/// Fold a note's body and its unmappable fields into the drawer content
/// MemPalace will store: the verbatim body, a blank line, then the fenced
/// envelope. Inverse of [`decode`](crate::palace_payload_envelope::decode()).
pub fn encode(body: &str, payload: &PalaceEnvelopePayload) -> Result<String, EnvelopeDecodeError> {
    let json = canonical_json(payload)?;
    Ok(format!(
        "{body}\n\n{OPEN_MARKER_PREFIX}{FORMAT_VERSION}\n{json}\n{CLOSE_MARKER}"
    ))
}

/// Encode the payload as canonical JSON: serde_json serializes struct fields
/// in declaration order, but the cross-language anchor requires KEY-SORTED
/// output. We therefore round-trip through a
/// `serde_json::Value` and re-serialize, whose object maps are BTree-backed
/// and thus sorted — and serde_json never escapes '/'.
fn canonical_json(payload: &PalaceEnvelopePayload) -> Result<String, EnvelopeDecodeError> {
    let value: serde_json::Value = serde_json::to_value(payload)
        .map_err(|e| EnvelopeDecodeError::MalformedJson(e.to_string()))?;
    serde_json::to_string(&value).map_err(|e| EnvelopeDecodeError::MalformedJson(e.to_string()))
}
