// codechi:test zit
use std::path::PathBuf;

use crate::resident::vault_resident_error::VaultResidentError;
use crate::resident::vault_watcher::VaultWatcher;

/// The refusal comes before any file read or thread, so a vault path that
/// does not exist is never touched.
#[test]
fn start_refuses_zero_poll_interval() {
    let watcher = VaultWatcher::new(PathBuf::from("/no/such/vault"), 0);
    assert_eq!(
        watcher.start(|_, _| {}),
        Err(VaultResidentError::InvalidPollInterval {
            setting: "vault poll interval".to_owned(),
            seconds: 0,
        })
    );
}
