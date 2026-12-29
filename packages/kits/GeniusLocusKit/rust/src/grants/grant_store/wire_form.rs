// wire_form.rs — the type-tagged JSON wire form of the scope_json and
// lifetime_json columns, and the key check both strict readers share.
//
// Serialize/Deserialize for GrantScope and GrantLifetime (`grant_scope_serde.rs`,
// `grant_lifetime_serde.rs`) write and read the
// type-tagged wire form of the scope_json and lifetime_json columns, the one
// form both ports use (GENIUSLOCUSKIT_SPEC I-9d):
//
//   {"type":"wholeEstate"}  {"type":"wing","name":…}  {"type":"room","name":…}
//   {"type":"latticeSubtree","udc_code":…}  {"type":"singleRow","id":"<lowercase uuid>"}
//   {"type":"permanent"}  {"type":"until","deadline":"YYYY-MM-DDTHH:MM:SS.fffZ"}
//   {"type":"decayWindow","seconds":N}
//
// serde_json writes the map entries in this order with no whitespace; Swift's
// `GrantWireForm` writes the same bytes, pinned by
// Tests/Conformance/grant_wire_form_vectors.json. The `until` deadline is
// millisecond ISO-8601 UTC text through the PersistenceKit codec, not a
// number, because the two ports count seconds from different epochs (2001
// in Swift, 1970 in Rust).
//
// The readers are strict: an unknown key, a missing payload, an unknown tag,
// a deadline that is not the codec's canonical text, or a singleRow id that
// is not the lowercase hyphenated spelling does not decode, so both ports
// accept the same texts. The pre-1.17 forms are refused before serde sees them
// (`decode_scope_column`, `decode_lifetime_column`).

/// Refuse a map whose keys are not exactly `type` plus `payload`.
pub(super) fn require_keys<E: serde::de::Error>(seen: &[String], payload: &[&str], tag: &str) -> Result<(), E> {
    let expected = payload.len() + 1;
    if seen.len() != expected || !payload.iter().all(|key| seen.iter().any(|s| s == key)) {
        return Err(E::custom(format!("keys {seen:?} do not match type '{tag}'")));
    }
    Ok(())
}
