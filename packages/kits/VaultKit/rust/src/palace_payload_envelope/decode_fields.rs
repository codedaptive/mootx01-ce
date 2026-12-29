use super::markers::{CLOSE_MARKER, OPEN_MARKER_PREFIX};
use super::{DecodedFields, EnvelopeDecodeError, FORMAT_VERSION};

/// Split a stored four-noun string back into its body and recovered field map.
/// The inverse of [`encode_fields`](crate::palace_payload_envelope::encode_fields()). Content with no open marker decodes as
/// `{ body: content, fields: {} }`.
pub fn decode_fields(content: &str) -> Result<DecodedFields, EnvelopeDecodeError> {
    let open_idx = match content.find(OPEN_MARKER_PREFIX) {
        Some(i) => i,
        None => {
            return Ok(DecodedFields {
                body: content.to_owned(),
                fields: std::collections::BTreeMap::new(),
            })
        }
    };
    let after_prefix = &content[open_idx + OPEN_MARKER_PREFIX.len()..];
    let line_end = after_prefix
        .find('\n')
        .ok_or(EnvelopeDecodeError::Unterminated)?;
    let version_token = after_prefix[..line_end].trim();
    let version: i64 = version_token.parse().map_err(|_| {
        EnvelopeDecodeError::MalformedJson(format!(
            "envelope version token '{version_token}' is not an integer"
        ))
    })?;
    if version != FORMAT_VERSION {
        return Err(EnvelopeDecodeError::UnsupportedVersion(version));
    }
    let json_start = open_idx + OPEN_MARKER_PREFIX.len() + line_end + 1;
    let close_rel = content[json_start..]
        .find(CLOSE_MARKER)
        .ok_or(EnvelopeDecodeError::Unterminated)?;
    let json_slice = content[json_start..json_start + close_rel].trim();
    let fields: std::collections::BTreeMap<String, serde_json::Value> =
        serde_json::from_str(json_slice)
            .map_err(|e| EnvelopeDecodeError::MalformedJson(e.to_string()))?;
    let body = content[..open_idx].trim().to_owned();
    Ok(DecodedFields { body, fields })
}
