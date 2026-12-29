use crate::config::ResultFormat;
use serde_json::Value;

/// B-6 write confirmation (SPEC § 5 B-6): true when a secondary backend's reply to a mirrored
/// write proves the write was stored. The reply is read by that backend's own
/// `resultFormat`, so after a swap each backend is confirmed in its own form.
///
/// Runs only after the mirror checks have passed: translation, transport,
/// a JSON reply, no `error` member, and no `result.isError`. A reply with no text item
/// fails under either form.
///
/// - `mootText`: the first text item must begin `filed memory ` (exact, lowercase, one
///   space) followed by a UUID in 8-4-4-4-12 hex form, either case. Anything after the
///   36 UUID characters is not read.
/// - `jsonObjects`: the first text item must parse as a JSON object. When `idKey` is set,
///   that object must hold a non-empty string under `idKey`. When `idKey` is absent, the
///   parse alone confirms. `contentKey` is not read: it describes query replies, which
///   the bridge relays and never parses.
///
/// A false result is a mirror failure. The caller counts it and records no mirror
/// latency. The client's reply is unaffected either way, and nothing is retried.
pub fn confirms_write(reply: &Value, format: &ResultFormat) -> bool {
    let Some(text) = first_text_item(reply) else {
        return false;
    };
    match format {
        ResultFormat::MootText => is_mootx_write_text(text),
        ResultFormat::JsonObjects { id_key, .. } => {
            // The strict parse is the whole test. Text that is not exactly one JSON
            // value, such as a trailing fragment after the object, is not a confirmed
            // write.
            let Ok(parsed) = serde_json::from_str::<Value>(text) else {
                return false;
            };
            let Some(object) = parsed.as_object() else {
                return false;
            };
            match id_key {
                None => true,
                Some(key) => object
                    .get(key)
                    .and_then(Value::as_str)
                    .is_some_and(|id| !id.is_empty()),
            }
        }
    }
}

/// The text of the first `result.content` element that is a `"type":"text"` object
/// holding a string `text`. Elements of any other type, and text-typed elements without
/// a string `text`, are skipped. Returns None when no such element exists.
fn first_text_item(reply: &Value) -> Option<&str> {
    reply
        .get("result")?
        .get("content")?
        .as_array()?
        .iter()
        .find_map(|item| {
            if item.get("type")?.as_str()? != "text" {
                return None;
            }
            item.get("text")?.as_str()
        })
}

/// Length of a canonical UUID string: 32 hex digits and four hyphens.
const UUID_LEN: usize = 36;

/// True when `text` begins `filed memory <UUID>`: the exact lowercase prefix with one
/// space, then a UUID. Bytes after the UUID are not read.
fn is_mootx_write_text(text: &str) -> bool {
    const PREFIX: &str = "filed memory ";
    let Some(rest) = text.strip_prefix(PREFIX) else {
        return false;
    };
    // `get` is None when fewer than 36 bytes remain or byte 36 is not a char boundary.
    // Either way the text cannot begin with a UUID.
    rest.get(..UUID_LEN).is_some_and(is_uuid)
}

/// True when `s` is exactly a UUID in 8-4-4-4-12 hex form. Hyphens sit at bytes 8, 13,
/// 18 and 23. Every other byte must be an ASCII hex digit, in either case.
fn is_uuid(s: &str) -> bool {
    let bytes = s.as_bytes();
    bytes.len() == UUID_LEN
        && bytes.iter().enumerate().all(|(i, &b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            _ => b.is_ascii_hexdigit(),
        })
}
