//! commands/preference/preference_keys.rs — decode a key the user typed; the refusal lists every
//! accepted key (shared by `validate` and `apply`).

use genius_locus_kit::EstatePreferenceKey;

use super::fact_extraction_key::FACT_EXTRACTION_KEY;
use super::PREFERENCE_TABLE_KEYS;

/// Decode a key the user typed; the refusal lists every accepted key.
pub(super) fn parse_key(text: &str) -> Result<EstatePreferenceKey, String> {
    EstatePreferenceKey::from_str(text)
        .ok_or_else(|| format!("unknown preference '{text}'; allowed: {}", allowed_keys()))
}

fn allowed_keys() -> String {
    std::iter::once(FACT_EXTRACTION_KEY).chain(EstatePreferenceKey::ALL.iter().map(|key| key.as_str()))
        .chain(PREFERENCE_TABLE_KEYS.iter().map(|(row, _)| row.as_str()))
        .chain(["fact_extraction.level.<kind>", "runtime_memory_budget_bytes", "feature_preference.<taskId>", "device_execution.<deviceId>.<taskId>"])
        .collect::<Vec<_>>().join(", ")
}
