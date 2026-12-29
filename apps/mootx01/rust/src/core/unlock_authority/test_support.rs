//! Fixtures shared by the `unlock_authority` tests.

use std::io;
use std::path::Path;

use crate::core::sensitivity_hashes;

/// A reader that must never be called: the refusal came first.
pub(super) fn never(_: &str) -> io::Result<String> {
    panic!("no prompt expected")
}

pub(super) fn with_secret(dir: &Path, password: &str) {
    let hashes = sensitivity_hashes::SensitivityHashes {
        restricted: None,
        secret: Some(sensitivity_hashes::TierHash::for_password(password).unwrap()),
    };
    sensitivity_hashes::save(dir, &hashes).unwrap();
}
