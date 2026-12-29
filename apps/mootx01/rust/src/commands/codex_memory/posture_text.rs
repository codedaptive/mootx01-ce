/// The "Estate at rest" text the doctor prints for an estate file in `state`.
pub(super) fn posture_text(state: persistence_kit::estate_migration::EstateFileState) -> &'static str {
    use persistence_kit::estate_migration::EstateFileState;
    match state {
        EstateFileState::Absent => "absent",
        EstateFileState::Empty => "empty (opens as a new estate)",
        EstateFileState::Plaintext => "plaintext (migration recommended)",
        EstateFileState::Ciphertext => "encrypted/ciphertext",
    }
}
