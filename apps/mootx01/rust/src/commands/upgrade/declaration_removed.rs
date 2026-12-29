use super::*;

/// Confirms the declaration repair left nothing at `record`'s manifest path.
/// Only NotFound from an lstat is gone. Anything found there counts as present,
/// a symlink included whatever it points at (an existence test that follows
/// links would call a dangling one gone), and an lstat that fails for any other
/// reason cannot confirm the removal. Both are the repair's failure (S-212): the
/// caller prints the shared failure line with the reason and writes nothing.
/// Something still present is a CLI-decided refusal; an lstat failure keeps the
/// `io::Error` as the owner cause, rendered after the shared prefix so the
/// reason reads `the plaintext declaration's removal could not be confirmed: <error>`.
pub(super) fn declaration_removed(record: &EstateRecord) -> StepResult {
    match std::fs::symlink_metadata(record.manifest_path()) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Ok(_) => Err(StepCause::refused("the plaintext declaration is still present after its removal")),
        Err(e) => Err(StepCause::owner_display(e)
            .context("the plaintext declaration's removal could not be confirmed")),
    }
}
