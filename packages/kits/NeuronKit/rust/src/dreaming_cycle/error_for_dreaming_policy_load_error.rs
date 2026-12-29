// dreaming_cycle/error_for_dreaming_policy_load_error.rs
//
// `Error` for `DreamingPolicyLoadError`.

use super::DreamingPolicyLoadError;

// No `source()`: `GeniusLocusKitError` does not implement `std::error::Error`.
impl std::error::Error for DreamingPolicyLoadError {}
