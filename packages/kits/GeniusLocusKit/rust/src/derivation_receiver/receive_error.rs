//! `ReceiveError`: why the receiver could not decide one received row.

use crate::derivations::DerivationStoreError;

/// Why the receiver could not decide one received row. `Invalid` is a stored
/// row this device cannot read as a valid derivation (a `DerivationStoreError::Invalid`:
/// a corrupt envelope, artifact or cited receipt, or an acceptance pointer that
/// does not match the result it names); `reconcile_derived_artifacts` counts
/// the row invalid and moves on. `Failure` is anything else (a storage failure,
/// or a LocusKit error other than the audit gate's refusal of a fact refresh,
/// which is `Refused`), which ends the pass.
#[derive(Debug,Clone,PartialEq,Eq)]
pub(crate) enum ReceiveError { Invalid(String), Failure(String) }
impl From<String> for ReceiveError { fn from(error: String) -> Self { ReceiveError::Failure(error) } }
impl From<&str> for ReceiveError { fn from(error: &str) -> Self { ReceiveError::Failure(error.into()) } }
impl From<DerivationStoreError> for ReceiveError {
    fn from(error: DerivationStoreError) -> Self {
        match error { DerivationStoreError::Invalid(reason) => ReceiveError::Invalid(reason),
            other => ReceiveError::Failure(other.to_string()) }
    }
}
impl From<ReceiveError> for String {
    fn from(error: ReceiveError) -> Self { match error { ReceiveError::Invalid(r) | ReceiveError::Failure(r) => r } }
}
