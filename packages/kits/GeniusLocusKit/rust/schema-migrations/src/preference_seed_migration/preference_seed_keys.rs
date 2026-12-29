// The preference keys the 1.8 -> 1.9 capsule seeds.

use genius_locus_kit::estate_preference::{EstatePreferenceKey, EstatePreferenceValue};

/// The preference keys the 1.8 → 1.9 capsule seeds: every key except
/// `FactExtraction` (seeded by the 1.7 → 1.8 capsule) and `FactExtractor`
/// (absent reads as `Nuextract`; no seeding capsule for the extractor choice).
pub fn preference_seed_keys() -> Vec<EstatePreferenceKey> {
    EstatePreferenceKey::ALL
        .into_iter()
        .filter(|key| {
            // The switches that default on. `fact_extraction` has its own
            // capsule, `fact_extractor` is an engine choice, and the chest
            // switches (ADR-027) default off and are never seeded.
            *key != EstatePreferenceKey::FactExtraction
                && key.default_value() == EstatePreferenceValue::On
        })
        .collect()
}
