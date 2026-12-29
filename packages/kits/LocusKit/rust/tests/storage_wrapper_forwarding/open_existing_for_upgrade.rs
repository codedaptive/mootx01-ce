// codechi:test zut
use std::sync::Arc;
use persistence_kit::*;
use super::support::{recording, schema, wrappers};

#[test]
fn open_existing_for_upgrade_reaches_the_base_and_returns_its_answer() {
    let mut mismatches = Vec::new();
    for name in ["InboundSyncStorage", "SensitivityFilteredStorage"] {
        for outcome in [
            Ok(()),
            Err(StorageError::BackendError { underlying: "open_existing_for_upgrade: refused".into() }),
        ] {
            let mut base = recording(false, None);
            Arc::get_mut(&mut base).unwrap().upgrade_attach = Some(outcome.clone());
            let as_storage: Arc<dyn Storage> = base.clone();
            let (_, wrapper) = wrappers(&as_storage).into_iter().find(|(n, _)| *n == name).unwrap();
            let got = (wrapper.open_existing_for_upgrade(&schema()), base.calls());
            let want = (outcome, vec!["open_existing_for_upgrade storage-wrapper-forwarding".to_string()]);
            if got != want {
                mismatches.push(format!("{name}: got {got:?}, want {want:?}"));
            }
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
