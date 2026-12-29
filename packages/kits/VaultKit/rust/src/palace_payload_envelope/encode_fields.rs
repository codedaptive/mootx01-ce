use super::markers::{CLOSE_MARKER, OPEN_MARKER_PREFIX};
use super::{EnvelopeDecodeError, FORMAT_VERSION};

/// Fold a `PalaceItem`'s body and its per-noun envelope-field map into the
/// string MemPalace stores for whichever native arg carries the noun's text.
/// The ONE canonical envelope for ALL four nouns — the same versioned
/// `MOOT-ENVELOPE v1` marker as [`encode`](crate::palace_payload_envelope::encode()). When `fields` is empty the body is
/// returned UNCHANGED (no empty envelope), matching the per-noun mapping's
/// "ride only when there is something to carry" rule.
pub fn encode_fields(
    body: &str,
    fields: &std::collections::BTreeMap<String, serde_json::Value>,
) -> Result<String, EnvelopeDecodeError> {
    if fields.is_empty() {
        return Ok(body.to_owned());
    }
    let json = canonical_fields_json(fields)?;
    Ok(format!(
        "{body}\n\n{OPEN_MARKER_PREFIX}{FORMAT_VERSION}\n{json}\n{CLOSE_MARKER}"
    ))
}

/// Encode a per-noun envelope-field map as canonical JSON: sorted top-level
/// keys (via `BTreeMap`), no slash escaping. Nested object keys in
/// `serde_json::Value` are serialized in their existing order; they are not
/// explicitly re-sorted here.
fn canonical_fields_json(
    fields: &std::collections::BTreeMap<String, serde_json::Value>,
) -> Result<String, EnvelopeDecodeError> {
    // Serialize through serde_json::Value to produce the final JSON string.
    let value = serde_json::to_value(fields)
        .map_err(|e| EnvelopeDecodeError::MalformedJson(e.to_string()))?;
    serde_json::to_string(&value).map_err(|e| EnvelopeDecodeError::MalformedJson(e.to_string()))
}
