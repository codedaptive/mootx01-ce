// codechi:test rit
use super::*;

// ── Index-state checkpoint lane ──────────────────────────────────────────

#[test]
fn index_state_advance_read_clear_round_trip() {
    let storage = in_memory_storage();
    storage
        .migrate(&CorpusIndexStateStore::schema_declaration())
        .expect("migrate");
    let store = CorpusIndexStateStore::new(storage);

    let state = CorpusIndexState {
        content_id: "drawer-1".into(),
        revision: 3,
        digest: content_digest("x"),
        index_version: 1,
        applied_cursor: Some("42".into()),
        updated_at_millis: NOW,
        operational_bitmap: 0,
    };
    store.advance(&state).expect("advance");
    store.advance(&state).expect("idempotent advance");
    assert_eq!(store.state("drawer-1").unwrap(), Some(state.clone()));

    store
        .advance(&CorpusIndexState {
            content_id: "drawer-2".into(),
            revision: 1,
            digest: content_digest("y"),
            index_version: 1,
            applied_cursor: None,
            updated_at_millis: NOW,
            operational_bitmap: 0,
        })
        .expect("advance 2");
    assert_eq!(
        store
            .all_states()
            .unwrap()
            .iter()
            .map(|s| s.content_id.clone())
            .collect::<Vec<_>>(),
        vec!["drawer-1", "drawer-2"]
    );

    store.clear("drawer-1").expect("clear");
    assert_eq!(store.state("drawer-1").unwrap(), None);
    store.clear_all().expect("clear all");
    assert!(store.all_states().unwrap().is_empty());
}

#[test]
fn index_state_survives_reopen_on_sqlite() {
    let scratch = ScratchDir::new("ixstate");
    let dir = scratch.path();
    let path = dir.join(format!("corpuskit-ixstate-{}.sqlite3", Uuid::new_v4()));
    let path_str = path.to_string_lossy().to_string();

    let state = CorpusIndexState {
        content_id: "drawer-1".into(),
        revision: 2,
        digest: content_digest("z"),
        index_version: 1,
        applied_cursor: None,
        updated_at_millis: NOW,
        operational_bitmap: 0,
    };
    {
        let config = EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: path_str.clone(),
                busy_timeout_secs: 5.0,
            },
        );
        let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("open"));
        storage
            .migrate(&CorpusIndexStateStore::schema_declaration())
            .expect("migrate");
        CorpusIndexStateStore::new(storage)
            .advance(&state)
            .expect("advance");
    }
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path_str.clone(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("reopen"));
    storage
        .migrate(&CorpusIndexStateStore::schema_declaration())
        .expect("migrate");
    let reread = CorpusIndexStateStore::new(storage)
        .state("drawer-1")
        .unwrap();
    assert_eq!(reread, Some(state));
}
