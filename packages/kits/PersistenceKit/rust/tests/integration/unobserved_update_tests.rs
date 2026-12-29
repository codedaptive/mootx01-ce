//! A SQLite update no subscription receives skips the change building and keeps
//! only its rows' keys (PERSISTENCEKIT_SPEC B-11, "An update nobody observes").
//! An observed update keeps the full path: its pre-read refuses a stored cell it
//! cannot decode.

mod fixture;

use fixture::fixture;
use persistence_kit::{IsolationLevel, Storage, StorageError, StorageEvent, TableChange};
use std::collections::{BTreeSet, HashSet};

/// Which subscription exists before the update of a row whose owner_id the
/// pre-read cannot decode: only one receiving `things` updates forces the full
/// path, whose pre-read refuses the update.
#[test]
fn only_an_update_subscription_forces_the_full_path() {
    let corrupt = |table: &str| StorageError::CorruptStoredValue {
        table: table.to_owned(), column: "owner_id".to_owned(), stored_text: "not-a-uuid".to_owned(),
    };
    // (case, cached, subscription, expected result)
    let cases: [(&str, bool, Option<(&str, &[StorageEvent])>, Result<usize, StorageError>); 5] = [
        ("nobody observes", false, None, Ok(2)),
        ("another table's update subscriber", false, Some(("others", &[StorageEvent::Update][..])), Ok(2)),
        ("insert and delete only", false,
            Some(("things", &[StorageEvent::Insert, StorageEvent::Delete][..])), Ok(2)),
        ("this table's update subscriber", false, Some(("things", &[StorageEvent::Update][..])), Err(corrupt("things"))),
        ("cache's all-tables subscriber", true, None, Err(corrupt("things"))),
    ];
    for (case, cached, subscription, expected) in cases {
        let fx = fixture(cached);
        fx.corrupt();
        let rx = subscription.map(|(table, events)| fx.observe(table, events));
        let result = fx.rename();
        let applied = result.is_ok();
        assert_eq!(format!("{result:?}"), format!("{expected:?}"), "{case}");
        let names = if applied { ["b", "z", "z"] } else { ["a", "a", "b"] };
        assert_eq!(fx.names(), names, "{case}: stored names");
        if applied {
            if let Some(rx) = rx {
                assert_eq!(rx.try_iter().count(), 0, "{case}: a non-update subscriber received a change");
            }
        }
    }
}

/// Inside a transaction block the unobserved update writes the same rows and
/// count; a subscriber registered after the statement and before COMMIT gets
/// one key-only change per updated row, and one registered for another table
/// gets none.
#[test]
fn a_subscriber_registered_before_commit_receives_key_only_changes() {
    let fx = fixture(false);
    let mut count = None;
    let mut receivers = None;
    fx.storage.transaction(IsolationLevel::Serializable, &mut |_| {
        count = Some(fx.rename()?);
        receivers = Some((
            fx.storage.observer().observe("things", BTreeSet::from([StorageEvent::Update]))?,
            fx.storage.observer().observe("others", BTreeSet::from([StorageEvent::Update]))?,
        ));
        Ok(())
    }).expect("transaction commits");
    assert_eq!(count, Some(2));
    assert_eq!(fx.names(), ["b", "z", "z"]);
    let (things, others) = receivers.unwrap();
    let changes: Vec<TableChange> = things.try_iter().collect();
    assert_eq!(
        changes.iter().map(|c| c.row_key.unwrap()).collect::<HashSet<_>>(),
        HashSet::from([fx.ids[0], fx.ids[1]]),
    );
    assert_eq!(changes.len(), 2, "one change per updated key");
    for change in &changes {
        assert_eq!(change.table, "things");
        assert_eq!(change.event, StorageEvent::Update);
        assert_eq!(change.values, None);
        assert_eq!(change.changed_columns, None);
    }
    assert_eq!(others.try_iter().count(), 0, "another table's subscriber received a change");
}
