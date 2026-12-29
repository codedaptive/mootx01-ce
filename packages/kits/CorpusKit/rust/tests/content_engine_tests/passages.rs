// Past 150 lines: the three passage-mode cases behind the standalone-passages feature (overlap windows, the policy bound per database, ranges indexed and aggregated to the content id).
use super::*;

#[cfg(feature = "standalone-passages")]
#[test]
fn passage_windows_use_token_overlap_deterministically() {
    let text = "one two three four five six seven";
    let ranges = corpus_kit::passage_ranges(text, 4, 2);
    let excerpts: Vec<&str> = ranges
        .iter()
        .map(|(start, length)| {
            std::str::from_utf8(&text.as_bytes()[*start..*start + *length]).unwrap()
        })
        .collect();
    assert_eq!(
        excerpts,
        vec!["one two three four", "three four five six", "five six seven"]
    );
}

#[cfg(feature = "standalone-passages")]
#[test]
fn passage_policy_is_bound_per_standalone_database() {
    let first = in_memory_storage();
    crate::common::schema_store::migrate_standalone_profile(first.as_ref(), true);
    let first_authority = corpus_kit::CorpusIndexConfigurationStore::new(Arc::clone(&first));
    let first_policy = CorpusIndexUnitPolicy::TokenWindows {
        window_tokens: 512,
        overlap_tokens: 64,
    };
    first_authority.bind(first_policy).unwrap();
    first_authority.bind(first_policy).unwrap();
    assert_eq!(
        first_authority.fingerprint().unwrap().as_deref(),
        Some("token-windows-v1:corpus-alphanumeric-v1:512:64")
    );
    let mismatch = first_authority.bind(
        CorpusIndexUnitPolicy::TokenWindows {
            window_tokens: 256,
            overlap_tokens: 32,
        },
    );
    assert!(matches!(mismatch, Err(CorpusKitError::InvalidConfiguration(_))));

    let second = in_memory_storage();
    crate::common::schema_store::migrate_standalone_profile(second.as_ref(), true);
    let second_authority = corpus_kit::CorpusIndexConfigurationStore::new(Arc::clone(&second));
    second_authority
        .bind(
            CorpusIndexUnitPolicy::TokenWindows {
                window_tokens: 256,
                overlap_tokens: 32,
            },
        )
        .unwrap();
    assert_eq!(
        second_authority.fingerprint().unwrap().as_deref(),
        Some("token-windows-v1:corpus-alphanumeric-v1:256:32")
    );

    // A pre-feature database with existing whole-content state cannot be
    // silently reinterpreted as passage-indexed.
    let existing = in_memory_storage();
    crate::common::schema_store::migrate_standalone_profile(existing.as_ref(), true);
    let mut row = BTreeMap::new();
    row.insert("item_id".to_string(), TypedValue::Text("existing-doc".into()));
    row.insert("length".to_string(), TypedValue::Int(10));
    existing.row_store().insert("iix_doclens", row).unwrap();
    let existing_authority =
        corpus_kit::CorpusIndexConfigurationStore::new(Arc::clone(&existing));
    let result = existing_authority.bind(
        CorpusIndexUnitPolicy::TokenWindows {
            window_tokens: 128,
            overlap_tokens: 16,
        },
    );
    assert!(matches!(result, Err(CorpusKitError::InvalidConfiguration(_))));
}

#[cfg(feature = "standalone-passages")]
#[test]
fn passage_mode_indexes_ranges_and_aggregates_to_content_id() {
    let (engine, store, storage) = make_standalone(CorpusIndexUnitPolicy::TokenWindows {
        window_tokens: 6,
        overlap_tokens: 2,
    });
    let text = "alpha beta gamma delta epsilon zeta \
                eta theta iota kappa lambda mu \
                nu xi omicron";
    let rec = store.put(text, "doc-p", NOW).unwrap();
    engine
        .apply_change(
            &CorpusContentChange::Upsert {
                id: "doc-p".into(),
                revision: rec.revision,
                digest: rec.digest.clone(),
            },
            Some("1"),
            NOW,
        )
        .unwrap();

    // Range rows exist, hold NO text, and are revision-bound.
    let rows = storage
        .row_store()
        .query("corpus_passages", None, &[], None, None)
        .unwrap();
    assert_eq!(rows.len(), 4);
    for row in &rows {
        assert!(row.get("text").is_none());
        if let Some(TypedValue::Int(revision)) = row.get("revision") {
            assert_eq!(*revision, rec.revision);
        }
    }

    // Derived vector keys are passage keys that parse back to the ID
    // (four overlapping passage keys; each carries binary + float lanes).
    let vec_keys = item_ids(&storage, "vectors", "item_id");
    assert_eq!(vec_keys.len(), 4);
    for key in &vec_keys {
        assert_eq!(corpus_kit::content_id_from_item_key(key), "doc-p");
    }

    // Recall aggregates to ONE hit with content identity + evidence.
    let hits = engine.recall("lambda mu", 10).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].id, "doc-p");
    let evidence = hits[0].evidence.clone().expect("passage evidence");
    let excerpt = &text.as_bytes()[evidence.utf8_start..evidence.utf8_start + evidence.utf8_length];
    assert!(String::from_utf8_lossy(excerpt).contains("lambda"));

    // Changed text replaces the passage set — no stale revision-1 keys.
    let rec2 = store.put("totally new words here", "doc-p", NOW).unwrap();
    engine
        .apply_change(
            &CorpusContentChange::Upsert {
                id: "doc-p".into(),
                revision: rec2.revision,
                digest: rec2.digest.clone(),
            },
            Some("2"),
            NOW,
        )
        .unwrap();
    let fresh = item_ids(&storage, "vectors", "item_id");
    for key in &fresh {
        assert!(key.contains(&format!("\u{1F}{}\u{1F}", rec2.revision)));
    }
}
