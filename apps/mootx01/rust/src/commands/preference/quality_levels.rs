//! commands/preference/quality_levels.rs — the `fact_extraction.level.<kind>` keys: the kind a
//! key names, its check, and its level in the open estate (shared by `validate`
//! and `apply`).

use genius_locus_kit::estate_preference_table::{FactQualityLevelError, FactQualityLevelSetting};
use genius_locus_kit::{EstateCoordinator, EstateHandle};

/// The fact kind a `fact_extraction.level.<kind>` key names, or `None` when
/// the key is not a quality level key. The kind is not checked here.
pub(super) fn quality_level_kind(key: &str) -> Option<&str> {
    key.strip_prefix(FactQualityLevelSetting::KEY_PREFIX)
}

/// Checks a quality level key's kind and, for a set, its level, with
/// `FactQualityLevelError`'s text.
pub(super) fn validate_quality_level(kind: &str, value: Option<&str>) -> Result<(), String> {
    if !FactQualityLevelSetting::KINDS.contains(&kind) {
        return Err(FactQualityLevelError::UnknownKind(kind.to_string()).to_string());
    }
    match value {
        Some(value) if FactQualityLevelSetting::level_named(value).is_none() =>
            Err(FactQualityLevelError::InvalidLevel { kind: kind.to_string(), value: value.to_string() }.to_string()),
        _ => Ok(()),
    }
}

/// One kind's level in the open estate, the default when unset.
pub(super) fn quality_level(coordinator: &EstateCoordinator, handle: &EstateHandle, kind: &str) -> Result<String, String> {
    let unreadable = |e: &dyn std::fmt::Debug| format!("could not read '{}': {e:?}", FactQualityLevelSetting::key(kind));
    let rows = coordinator.preference_table(handle).map_err(|e| unreadable(&e))?
        .quality_level_rows().map_err(|e| unreadable(&e))?;
    Ok(rows.get(kind).cloned().unwrap_or_else(|| FactQualityLevelSetting::DEFAULT_LEVEL.to_string()))
}
