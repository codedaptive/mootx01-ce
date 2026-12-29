//! Small shared helpers: estate fingerprint families and id spellings.
use super::*;

/// The fingerprint families of the estate `estate_uuid`, hashed in uppercase
/// `uuidString` form ([`uuid_text`]; LOCUSKIT_SPEC § 5 B-7c). The uppercase form
/// is what the Swift port hashes, so both ports produce the same fingerprint.
/// Every store write that stores a `content_fingerprint` builds its families
/// here, so the hash text is chosen in one place.
pub(super) fn estate_families(estate_uuid: &Uuid) -> EstateFingerprintFamilies {
    EstateFingerprintFamilies::new(uuid_text(estate_uuid))
}

/// Every id in `ids` in each of its stored spellings
/// (`id_binding::texts_id_spellings`: as given, then the other letter case of
/// a UUID), deduplicated, as IN-list values. A drawer row stores one spelling,
/// so it matches exactly one value and a chunked count never counts it twice.
pub(super) fn id_spelling_values(ids: &[String]) -> Vec<TypedValue> {
    let mut seen = HashSet::new();
    texts_id_spellings(ids)
        .into_iter()
        .filter(|text| seen.insert(text.clone()))
        .map(TypedValue::Text)
        .collect()
}
