use persistence_kit::row_key_derivation::id_spellings_from_text;

/// The spellings to look `text` up by, PersistenceKit's
/// [`id_spellings_from_text`]: the text as given first, then, when it is UUID
/// text ([`parse_uuid_text`](persistence_kit::row_key_derivation::parse_uuid_text): 36 bytes, hyphenated, the only form either port
/// writes), its uppercase and lowercase forms; without repeats. Text that is
/// not a UUID is looked up as given only, so a non-UUID id never matches
/// another id that differs in case.
pub fn text_id_spellings(text: &str) -> Vec<String> {
    id_spellings_from_text(text)
}
