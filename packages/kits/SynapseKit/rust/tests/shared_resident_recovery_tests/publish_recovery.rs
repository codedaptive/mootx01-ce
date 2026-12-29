// codechi:test zit
//! Recovery owed by publication: a publish whose sidecar write failed retries and
//! serves exactly the committed rows, and caller staging that rolls back is never
//! served or published.

use super::*;

/// A publish whose sidecar write fails reports the error and owes a rebuild. The retry then
/// serves exactly the committed rows: the window's replacement and new rows, minus a deleted
/// base row. The retry writes no durable vector, shadow or registry row, and it runs on the
/// same shared handle. A shadow generation stays open beside the window throughout.
// slow: asserted recovery cases include the 257-position window past the 256 publish limit; ~1.0 s alone (serial runs, 2026-11-05, debug build).
#[test]
fn failed_publish_retry_serves_committed_rows() {
    // 256 new positions + one replacement exceed INCREMENTAL_PUBLISH_LIMIT (256).
    // The injected sidecar failure occurs at flush, before branch selection.
    for (rows, delete) in [(6, false), (256, false), (6, true), (256, true)] {
        let case = format!("rows={rows} delete={delete}");
        let rig = Rig::new(true);
        let base = rig.publish_base();
        open_shadow(&rig);
        let mut expected = rig.owe_publication(rows, &base);
        if delete {
            rig.store
                .delete_vectors(&[VectorExactKey::new("chunk-2", 0, MODEL)])
                .expect("delete base row");
            expected.remove("chunk-2");
        }

        let durable_before = rig.durable_state();
        rig.store.publish_resident_index().expect("retry publish");
        assert_eq!(
            rig.durable_state(),
            durable_before,
            "{case}: recovery must not write vector, shadow or registry rows"
        );
        expect_serves(&rig.store, &expected, &case);
        let shared = VectorStore::shared_for(rig.storage.clone(), rig.sidecar.clone()).expect("shared store");
        assert!(Arc::ptr_eq(&shared, &rig.store), "{case}: the retry must run on the same shared handle");
    }
}

/// Caller staging that rolls back is never served after the next publish, with a sidecar or
/// without one, for a small or a full publish. The committed rows, including a committed
/// transaction, stay served at their engrams. PersistenceKit notifies the committed
/// transactional rows and none of the rolled-back rows.
#[test]
fn rolled_back_staging_is_absent_after_publish() {
    // 256 new positions + one replacement exceed INCREMENTAL_PUBLISH_LIMIT (256);
    // none of that staging may survive rollback or emit commit notifications.
    for (sidecar, staged_count) in [(false, COMMITTED), (false, 256), (true, COMMITTED), (true, 256)] {
        let case = format!("sidecar={sidecar} staged={staged_count}");
        let rig = Rig::new(sidecar);
        let committed = committed_items();
        rig.store.begin_deferred_index().expect("begin window");
        rig.store.add_payloads(&inputs(MODEL, &committed)).expect("commit rows");
        let mark = rig.foreign.gate.accepted().len();

        let staged = inputs(MODEL, &staged_items(staged_count));
        stage_in_transaction(&rig.storage, &rig.store, &staged, false);
        let transactional = transactional_items();
        stage_in_transaction(&rig.storage, &rig.store, &inputs(MODEL, &transactional), true);

        let durable_before = rig.durable_state();
        rig.store.publish_resident_index().expect("publish");
        assert_eq!(rig.durable_state(), durable_before, "{case}: rollback and publish must not change durable rows");

        let mut expected: Expected = committed.iter().cloned().collect();
        expected.extend(transactional.iter().cloned());
        expect_serves(&rig.store, &expected, &case);

        let accepted = rig.foreign.gate.accepted();
        let since: BTreeSet<String> = accepted[mark..].iter().filter_map(item_of).map(str::to_string).collect();
        assert_eq!(
            since,
            names(&transactional),
            "{case}: PersistenceKit must notify the committed transactional rows and no rolled-back row"
        );
        let notified: BTreeSet<String> = accepted.iter().filter_map(item_of).map(str::to_string).collect();
        assert!(notified.is_superset(&names(&committed)), "{case}: PersistenceKit must notify every committed row");
    }
}
