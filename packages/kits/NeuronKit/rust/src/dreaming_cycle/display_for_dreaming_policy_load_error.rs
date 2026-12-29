// dreaming_cycle/display_for_dreaming_policy_load_error.rs
//
// `Display` for `DreamingPolicyLoadError`.

use super::DreamingPolicyLoadError;

impl std::fmt::Display for DreamingPolicyLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CoordinatorPoisoned => f.write_str("coordinator lock poisoned"),
            Self::Glk(error) => error.fmt(f),
        }
    }
}
