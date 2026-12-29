// codechi:test zit
use persistence_kit::{inmemory::InMemoryStorage, Storage, WalCheckpointMode};
use uuid::Uuid;

#[test]
fn checkpoint_wal_default_answers_no_wal() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    for mode in [WalCheckpointMode::Passive, WalCheckpointMode::Truncate] {
        let result = storage.checkpoint_wal(mode).unwrap();
        assert!(!result.busy, "{mode:?}");
        assert_eq!(result.log, -1, "{mode:?}");
        assert_eq!(result.checkpointed, -1, "{mode:?}");
    }
}
