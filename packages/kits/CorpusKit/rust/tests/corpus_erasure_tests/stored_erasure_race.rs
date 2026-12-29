// codechi:test rit
use super::*;

/// A requested insert that loses a race to a winner planted after the missing-key lookup. The real
/// backend returns `DuplicateKey` for the requested insert, and the winner is then validated: a
/// corrupt winner is refused with `DecodingFailure`, and a valid winner folds to the requested stamp.
/// In both cases the winner row keeps every column it was planted with. The corrupt winner is filed
/// under T, so the S scan never sees it: only the keyed lookup after `DuplicateKey` can refuse it,
/// while an independent post-write S read still returns the older fact.
/// No Swift twin: native Rust path (the raced-insert retry).
#[test]
fn stored_erasure_raced_duplicate_must_validate_winner() {
    let _guard = shared_lock();
    let older = hlc(T_EXPUNGE, 0, 2);
    let requested = hlc(T_EXPUNGE, 1, 2);
    for (name, corrupt) in [("corrupt winner", true), ("valid winner", false)] {
        let b = Device::open_on("raced-duplicate", Backend::InMemory);
        b.storage.row_store().insert("corpus_erasures", c_origin_erasure(SOURCE_S, older)).expect("plant the valid older fact");
        // The corrupt winner's source is T, so the S scan never reads it; the valid winner is S's own fact.
        let (winner_source, winner_stamp) = if corrupt { (SOURCE_T, hlc(T_EXPUNGE, 9, 2)) } else { (SOURCE_S, requested) };
        let mut winner = c_origin_erasure(winner_source, winner_stamp);
        winner.insert("id".into(), TypedValue::Uuid(erasure_uuid(SOURCE_S, requested)));
        let race = Arc::new(RequestedKeyRace {
            key: erasure_uuid(SOURCE_S, requested),
            winner: winner.clone(),
            attempts: AtomicUsize::new(0),
            duplicate: AtomicBool::new(false),
        });
        let racing: Arc<dyn Storage> = Arc::new(RacingStorage { base: Arc::clone(&b.storage), race: Arc::clone(&race) });

        let recorded = CorpusErasureStore::new(racing).record_erasure(SOURCE_S, requested);
        assert_eq!(race.attempts.load(Ordering::SeqCst), 1, "{name}: exactly one requested insert is attempted");
        assert!(race.duplicate.load(Ordering::SeqCst), "{name}: the requested insert meets the winner as DuplicateKey");
        let rows = b.erasure_rows();
        assert_eq!(rows.len(), 2, "{name}: the older fact and the winner, and no other row");
        assert!(rows.contains(&winner), "{name}: the winner row keeps every column it was planted with");
        assert!(rows.contains(&c_origin_erasure(SOURCE_S, older)), "{name}: the older fact is unchanged");
        let standing = CorpusErasureStore::new(Arc::clone(&b.storage)).erasure_stamp(SOURCE_S);
        let expected = if corrupt { older } else { requested };
        assert!(
            matches!(&standing, Ok(Some(held)) if *held == expected),
            "{name}: erasure_stamp(S) after the race must be {expected:?}, got {standing:?}"
        );
        if corrupt {
            assert!(
                matches!(&recorded, Err(corpus_kit::CorpusKitError::DecodingFailure(_))),
                "{name}: the corrupt winner must be refused with DecodingFailure, got {recorded:?}"
            );
        } else {
            assert!(
                matches!(&recorded, Ok(held) if *held == requested),
                "{name}: the valid winner folds to the requested stamp, got {recorded:?}"
            );
        }
    }
}
