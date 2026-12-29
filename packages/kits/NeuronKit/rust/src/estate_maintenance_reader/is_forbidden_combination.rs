// estate_maintenance_reader/is_forbidden_combination.rs
//
// The `is_forbidden_combination` function: the invariant I-3 predicate the
// maintenance scan applies to each live Cluster-A drawer. Swift twin:
// `MaintenanceDaemon.isForbiddenCombination`.

use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity};
use locus_kit::drawer::Drawer;

/// Invariant I-3: a drawer may not be both secret and publicly exportable;
/// a row failing it is a discipline violation the daemon proposes.
///
/// Sensitivity uses the downward decode `adjective_sensitivity`, which reads
/// every undeclared raw as `Secret` (Swift `adjectiveSensitivity` does the
/// same), so both ports flag the same rows. An undeclared exportability raw
/// reads as `Private` and is not flagged.
///
/// Kept apart from SubstrateLib's forbidden-combination rule (rust
/// `row_state/check_forbidden_combinations.rs`, which refuses only raw 48
/// with exportability 32) because this copy reads undeclared sensitivity
/// raws as secret (NEURONKIT_SPEC:1122); similar functions stay separate
/// until they converge (small-files rule 6).
pub(super) fn is_forbidden_combination(drawer: &Drawer) -> bool {
    drawer.adjective_sensitivity() == AdjectiveSensitivity::Secret
        && drawer.exportability() == AdjectiveExportability::Public
}
