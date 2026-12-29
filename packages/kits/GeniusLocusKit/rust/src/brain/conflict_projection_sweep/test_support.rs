// Shared fixtures for the conflict projection sweep tests: facts, event-time
// and sensitivity maps, and facts carrying their own sensitivity.

use std::collections::HashMap;

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::kg_fact::KGFact;

pub(super) fn fact(id: &str, subject: &str, object: &str, source: &str) -> KGFact {
    KGFact::new(
        id.into(),
        subject.into(),
        "Employer".into(),
        object.into(),
        source.into(),
        // Epoch milliseconds (the LocusKit Rust clock).
        1_700_000_000_000,
    )
}

pub(super) fn seconds(entries: &[(&str, i64)]) -> HashMap<String, i64> {
    entries.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}

/// A fact carrying `sensitivity` on its own adjective axis.
///
/// Sensitivity lives at bits 6–11 of `adjective_bitmap` (cookbook
/// §2.3, the same layout `Drawer` uses). LocusKit publishes the
/// decoder (`KGFact::adjective_sensitivity`) but no encoder, so the
/// shift is written out here rather than hidden behind a local helper
/// that would silently rot if the field ever moved. The helper asserts
/// the round-trip through `adjective_sensitivity` itself, so every test
/// that builds a fact here fails at the fixture if the layout moves.
pub(super) fn sensitive_fact(
    id: &str,
    subject: &str,
    object: &str,
    source: &str,
    sensitivity: AdjectiveSensitivity,
) -> KGFact {
    let mut f = fact(id, subject, object, source);
    f.adjective_bitmap = sensitivity.raw_value() << 6;
    assert_eq!(
        f.adjective_sensitivity(),
        sensitivity,
        "the bits 6-11 shift no longer round-trips through KGFact::adjective_sensitivity"
    );
    f
}

/// Both source drawers at the Normal tier — the setup the ceiling
/// tests share, so the only sensitivity in play is the facts'
/// own.
pub(super) fn normal_drawers() -> HashMap<String, i64> {
    seconds(&[
        ("d1", AdjectiveSensitivity::Normal.raw_value()),
        ("d2", AdjectiveSensitivity::Normal.raw_value()),
    ])
}
