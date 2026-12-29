use persistence_kit::TypedValue;
use uuid::Uuid;

/// A row key from an `id` value a peer sent: a UUID, or its canonical text form. The text must
/// be the 36-character hyphenated form, in any case, matching Swift's explicit
/// `CorpusErasureStore.canonicalUUID` check. `Uuid::parse_str` alone also takes simple,
/// braced and urn spellings, which the inbound key contract refuses (SPEC § 13.4).
/// A non-canonical text id is no key: a chunk or an erasure row under it is refused. An
/// accepted key is stored typed, whatever spelling it arrived in (SPEC § 13.4).
pub(super) fn row_key(value: &TypedValue) -> Option<Uuid> {
    match value {
        TypedValue::Uuid(u) => Some(*u),
        TypedValue::Text(s) => canonical_uuid_text(s),
        _ => None,
    }
}

/// `text` as a UUID when it is exactly `xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx` (hex digits in
/// any case, hyphens at offsets 8, 13, 18 and 23).
fn canonical_uuid_text(text: &str) -> Option<Uuid> {
    let bytes = text.as_bytes();
    let canonical = bytes.len() == 36
        && bytes.iter().enumerate().all(|(offset, byte)| match offset {
            8 | 13 | 18 | 23 => *byte == b'-',
            _ => byte.is_ascii_hexdigit(),
        });
    if canonical { Uuid::parse_str(text).ok() } else { None }
}
