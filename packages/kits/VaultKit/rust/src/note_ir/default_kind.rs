/// The JSON-absent default for `NoteIR.kind` — the discriminator value
/// for an ordinary note.
pub(super) fn default_kind() -> String {
    "note".to_owned()
}
