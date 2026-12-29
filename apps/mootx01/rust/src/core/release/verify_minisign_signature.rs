//! Verifies a release signature with the bundled key.

use std::path::Path;

use super::release_error::ReleaseError;
use super::{verify_minisign_signature_with, MINISIGN_TIMEOUT};

/// Verify a detached minisign Ed25519 signature of `signed_file` using the
/// `sig_file` (.minisig) and the project's bundled public key.
///
/// Fails closed if the embedded public key contains the PLACEHOLDER sentinel,
/// `minisign` is absent, or signature verification fails. An absent `minisign`
/// returns install instructions. Each child (the `--version` probe and the `-V`
/// verification) is bounded by `MINISIGN_TIMEOUT` (30 s). On expiry the child is
/// killed, reaping is bounded by `MINISIGN_REAP_GRACE` (2 s), and verification
/// returns an error naming the child and the bound.
///
/// Verification runs in a subprocess to avoid a minisign crate dependency.
///
/// Called from `download_and_verify` after SHA-256 and before extraction.
/// Linux/POSIX is the primary use case; the function is still compiled on all
/// platforms and applies the same fail-closed logic.
pub fn verify_minisign_signature(signed_file: &Path, sig_file: &Path) -> Result<(), ReleaseError> {
    verify_minisign_signature_with(
        Path::new("minisign"),
        &[],
        MINISIGN_TIMEOUT,
        MINISIGN_TIMEOUT,
        signed_file,
        sig_file,
    )
}
