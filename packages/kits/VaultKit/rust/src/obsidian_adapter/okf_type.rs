//! `okf_type`: the OKF `type:` value for a NoteIR kind.

// MARK: - OKF helpers

/// Derive the OKF `type:` value from a NoteIR kind string.
///
/// Mapping: `"note"→"Note"`, `"fact"→"Fact"`, `"journal"→"Journal"`,
/// else the kind with its first character uppercased.
pub(crate) fn okf_type(kind: &str) -> String {
    match kind {
        "note" => "Note".to_owned(),
        "fact" => "Fact".to_owned(),
        "journal" => "Journal".to_owned(),
        other => {
            let mut chars = other.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => {
                    let mut s = first.to_uppercase().to_string();
                    s.push_str(chars.as_str());
                    s
                }
            }
        }
    }
}
