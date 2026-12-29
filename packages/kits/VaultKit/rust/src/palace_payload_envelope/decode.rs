use super::markers::{CLOSE_MARKER, OPEN_MARKER_PREFIX};
use super::{Decoded, EnvelopeDecodeError, PalaceEnvelopePayload, FORMAT_VERSION};

/// Split stored drawer content back into its body and recovered payload.
/// Content with no open marker decodes as `{ body: content, payload: None }`
/// — a foreign drawer is read as plain prose, never an error.
pub fn decode(content: &str) -> Result<Decoded, EnvelopeDecodeError> {
    let open_idx = match content.find(OPEN_MARKER_PREFIX) {
        Some(i) => i,
        None => {
            return Ok(Decoded {
                body: content.to_owned(),
                payload: None,
            })
        }
    };
    // Version digits run from after the prefix to the end of the marker line.
    let after_prefix = &content[open_idx + OPEN_MARKER_PREFIX.len()..];
    let line_end = after_prefix
        .find('\n')
        .ok_or(EnvelopeDecodeError::Unterminated)?;
    let version_token = after_prefix[..line_end].trim();
    let version: i64 = version_token
        .parse()
        .map_err(|_| EnvelopeDecodeError::MalformedJson(format!(
            "envelope version token '{version_token}' is not an integer"
        )))?;
    if version != FORMAT_VERSION {
        return Err(EnvelopeDecodeError::UnsupportedVersion(version));
    }
    // JSON runs from after the marker line to before the close marker.
    let json_start = open_idx + OPEN_MARKER_PREFIX.len() + line_end + 1;
    let close_rel = content[json_start..]
        .find(CLOSE_MARKER)
        .ok_or(EnvelopeDecodeError::Unterminated)?;
    let json_slice = content[json_start..json_start + close_rel].trim();
    let payload: PalaceEnvelopePayload = serde_json::from_str(json_slice)
        .map_err(|e| EnvelopeDecodeError::MalformedJson(e.to_string()))?;
    let body = content[..open_idx].trim().to_owned();
    Ok(Decoded {
        body,
        payload: Some(payload),
    })
}
