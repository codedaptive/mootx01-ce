//! `ModesManifest`: User-owned per-estate modes-preference config stored in the estate preferences
//! table's `"modes_config"` setting row.

// ---------------------------------------------------------------------------
// ModesManifest
// ---------------------------------------------------------------------------

/// User-owned per-estate modes-preference config stored in the estate
/// preferences table's `"modes_config"` setting row.
///
/// Two preferences:
/// - `sticky_enabled` (default `true`): when `false`, mode declarations are
///   advisory-only — accepted and hinted but never recorded as sticky state.
/// - `coaching_calls` (default `25`, `0 = off`): how many moot tool calls
///   between periodic coaching blocks.
///
/// An absent or malformed manifest key falls back to `ModesManifest::default()`
/// — the same behaviour as an unprovisioned estate.
///
/// Wire format: `{"sticky_enabled":true,"coaching_calls":25}` — snake_case keys
/// matching the other provisioned-manifest families.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq)]
pub struct ModesManifest {
    /// Whether sticky mode declarations persist across calls. Default `true`.
    /// JSON key `"sticky_enabled"`. Absent key fills with `true`.
    #[serde(default = "ModesManifest::default_sticky_enabled", rename = "sticky_enabled")]
    pub sticky_enabled: bool,

    /// How many moot tool calls between periodic coaching blocks. `0 = off`.
    /// Default `25`. JSON key `"coaching_calls"`. Absent key fills with `25`.
    #[serde(default = "ModesManifest::default_coaching_calls", rename = "coaching_calls")]
    pub coaching_calls: usize,
}

impl Default for ModesManifest {
    /// Spec-default: `sticky_enabled = true`, `coaching_calls = 25`.
    /// An estate with no `"modes_config"` setting row resolves to this value.
    fn default() -> Self {
        Self { sticky_enabled: true, coaching_calls: 25 }
    }
}

impl ModesManifest {
    fn default_sticky_enabled() -> bool { true }
    fn default_coaching_calls() -> usize { 25 }
}
