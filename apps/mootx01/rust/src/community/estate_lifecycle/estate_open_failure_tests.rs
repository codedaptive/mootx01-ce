// codechi:test zut
use crate::community::estate_lifecycle::EstateOpenFailure;

#[test]
fn community_open_failure_diagnoses_are_bounded() {
    for (failure, text) in [
        (EstateOpenFailure::CorruptManifest, "The canonical store failed its integrity check; no replacement estate was created."),
        (EstateOpenFailure::EstateIntegrity, "The canonical store failed its integrity check; no replacement estate was created."),
        (EstateOpenFailure::KeyMismatch, "The estate encryption key does not match; key custody verification failed."),
        (EstateOpenFailure::EstateLocked, "The estate is locked by another process."),
        (EstateOpenFailure::AlreadyOpen, "The estate connection is already open."),
        (EstateOpenFailure::WalNotEmpty, "The WAL is non-empty after a truncating checkpoint."),
        (EstateOpenFailure::OtherDaemonError, "An unexpected daemon error prevented the estate from opening."),
        (EstateOpenFailure::Storage, "The estate storage backend reported an error during open."),
        (EstateOpenFailure::Unexpected, "An unexpected error prevented the estate from opening."),
    ] { assert_eq!(failure.diagnosis(), text); }
}
