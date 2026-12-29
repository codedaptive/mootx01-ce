/// Reject a verb that is not a member of `allowed`. Returns a typed
/// error (never a silent drop, never a substituted default): a
/// silently-dropped or silently-substituted audit entry is worse than a
/// rejected write, because the evidence surface would then lie by omission.
pub fn validate(verb: &str, allowed: &[&str]) -> Result<(), crate::error::LocusKitError> {
    if allowed.contains(&verb) {
        Ok(())
    } else {
        Err(crate::error::LocusKitError::InvalidContent(format!(
            "unknown audit verb {verb:?}; expected one of {allowed:?}"
        )))
    }
}
