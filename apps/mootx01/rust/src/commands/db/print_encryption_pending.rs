use super::*;

/// Prints the encryption-pending notice for `record` on stdout, after `indent`. A failed check
/// is a warning on stderr, and the command still succeeds.
pub(super) fn print_encryption_pending(record: &EstateRecord, indent: &str) {
    match encryption_pending_notice(record) {
        Ok(Some(notice)) => println!("{indent}{notice}"),
        Ok(None) => {}
        Err(detail) => eprintln!("warning: could not check encryption posture for '{}': {detail}", record.name),
    }
}
