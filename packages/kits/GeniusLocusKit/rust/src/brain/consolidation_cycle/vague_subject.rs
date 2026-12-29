// brain/consolidation_cycle/vague_subject.rs — the deterministic subject
// of a vague item.

/// Deterministic subject for a vague item: the rendering's first non-empty
/// line, character-capped to the store contract. Never returns empty for
/// the renderings `compose_and_distill` produces (it rejects all-blank
/// clusters).
pub fn vague_subject(rendering: &str) -> String {
    let first_line = rendering
        .lines()
        .find(|l| !l.is_empty())
        .unwrap_or(rendering);
    first_line
        .chars()
        .take(locus_kit::drawer_store::SUBJECT_LENGTH_CONTRACT)
        .collect()
}
