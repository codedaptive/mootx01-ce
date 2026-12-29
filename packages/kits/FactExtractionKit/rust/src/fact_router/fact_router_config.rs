use super::{FactRouterGroup, FactRouterThresholdMode, FactSettingSource};
use std::collections::BTreeMap;

/// The selector package's `router_config.json`, read as Swift's
/// `FactRouterConfig` reads it (a key repeated in an object refuses it):
/// `schema_version` 1, `threshold_mode` (`bins`
/// when absent), `ceiling` >= 1, and per group its `variants` (`id`, `model`
/// `gliclass` or `arctic`), `templates`, `trusted`, `cut` (→ `byte`) and,
/// optional, `curves` (`K`, `KF`, `L_table`), which the curves mode requires
/// of every group. Every other field is provenance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactRouterConfig {
    /// The effective threshold mode: the setting when given, else the
    /// package's own (`package_mode`).
    pub mode: FactRouterThresholdMode,
    /// Where `mode` came from.
    pub mode_source: FactSettingSource,
    /// The mode the package alone gives: its `threshold_mode`, `Bins` when it
    /// states none. A selected extractor folds `mode` into its execution
    /// identity only when it differs from this, so an estate whose setting
    /// changes nothing never re-extracts.
    pub package_mode: FactRouterThresholdMode,
    pub ceiling: usize,
    pub groups: BTreeMap<String, FactRouterGroup>,
    /// Variant id → model kind (`gliclass` or `arctic`), over every group.
    pub variant_models: BTreeMap<String, String>,
}
