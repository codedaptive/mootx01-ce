// codechi:test zut
use std::sync::Arc;
use persistence_kit::*;
use super::support::{recording, wrappers};

#[test]
fn database_has_user_tables_reaches_the_base_and_returns_its_answer() {
    let mut mismatches = Vec::new();
    for name in ["InboundSyncStorage", "SensitivityFilteredStorage"] {
        for outcome in [
            Ok(true),
            Ok(false),
            Err(StorageError::BackendError { underlying: "database_has_user_tables: refused".into() }),
        ] {
            let mut base = recording(false, None);
            Arc::get_mut(&mut base).unwrap().user_tables = Some(outcome.clone());
            let as_storage: Arc<dyn Storage> = base.clone();
            let (_, wrapper) = wrappers(&as_storage).into_iter().find(|(n, _)| *n == name).unwrap();
            let got = (wrapper.database_has_user_tables(), base.calls());
            let want = (outcome, vec!["database_has_user_tables".to_string()]);
            if got != want {
                mismatches.push(format!("{name}: got {got:?}, want {want:?}"));
            }
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
