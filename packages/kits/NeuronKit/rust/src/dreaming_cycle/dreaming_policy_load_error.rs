// dreaming_cycle/dreaming_policy_load_error.rs
//
// The `DreamingPolicyLoadError` enum.

/// Why a dreaming policy read failed, as returned by
/// `DreamingPolicyStore::try_load_policy`. `Glk` keeps GLK's error typed and
/// unchanged (NEURONKIT_SPEC § 6 surfaces upstream GLK verb errors
/// unchanged); a poisoned coordinator is a Rust-only error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DreamingPolicyLoadError {
    /// The coordinator mutex cannot be acquired because it is poisoned.
    CoordinatorPoisoned,
    /// The GLK metadata read failed, with GLK's own error.
    Glk(genius_locus_kit::GeniusLocusKitError),
}
