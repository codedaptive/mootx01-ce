// codechi:test zit
//! Row and blob changes are delivered at commit, in order, once; rollbacks and nested levels discard their own.

use persistence_kit::{BlobEvent, IsolationLevel};
use uuid::Uuid;

use super::support::{BACKENDS, drained, fixture, insert, observe, rolled_back};

#[test]
fn rollback_notifies_nothing() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        let rx = observe(&fx.storage);
        let storage = fx.storage.clone();
        let result = fx.storage.transaction(IsolationLevel::Serializable, &mut |_| {
            insert(storage.as_ref(), Uuid::new_v4())?;
            insert(storage.as_ref(), Uuid::new_v4())?;
            Err(rolled_back())
        });
        assert!(result.is_err());
        assert!(drained(&rx).is_empty(), "{backend:?}: observers saw rolled-back writes");
    }
}

#[test]
fn commit_notifies_in_order_after_commit() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        let rx = observe(&fx.storage);
        let storage = fx.storage.clone();
        let ids: Vec<Uuid> = (0..5).map(|_| Uuid::new_v4()).collect();
        let mut early = Vec::new();
        fx.storage
            .transaction(IsolationLevel::Serializable, &mut |_| {
                for id in &ids {
                    insert(storage.as_ref(), *id)?;
                }
                early = drained(&rx);
                Ok(())
            })
            .unwrap();
        assert!(early.is_empty(), "{backend:?}: notifications delivered before the commit: {early:?}");
        assert_eq!(drained(&rx), ids, "{backend:?}: committed writes notify once, in write order");
    }
}

/// A nested level that rolls back discards only its own changes; a nested
/// level that is released keeps them for the outer commit.
#[test]
fn nested_levels_keep_or_discard_their_own_changes() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        let rx = observe(&fx.storage);
        let storage = fx.storage.clone();
        let (outer, kept, dropped) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        fx.storage
            .transaction(IsolationLevel::Serializable, &mut |_| {
                insert(storage.as_ref(), outer)?;
                storage.transaction(IsolationLevel::Serializable, &mut |_| insert(storage.as_ref(), kept))?;
                let nested = storage.transaction(IsolationLevel::Serializable, &mut |_| {
                    insert(storage.as_ref(), dropped)?;
                    Err(rolled_back())
                });
                assert!(nested.is_err());
                Ok(())
            })
            .unwrap();
        assert_eq!(drained(&rx), vec![outer, kept], "{backend:?}: nested rollback must drop only its own change");
    }
}

/// A savepoint rollback drops its own blob puts and deletes without losing
/// enclosing or released-savepoint changes, even when rows and blobs interleave.
#[test]
fn nested_level_rollback_drops_its_own_blob_changes() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        fx.storage.blob_store().put("restored", b"seed").unwrap();
        let rx = fx.storage.observer().observe_blobs();
        let row_rx = observe(&fx.storage);
        let storage = fx.storage.clone();
        let (outer, kept, dropped) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        fx.storage
            .transaction(IsolationLevel::Serializable, &mut |txn| {
                insert(storage.as_ref(), outer)?;
                txn.blob_store().put("outer", b"outer")?;
                storage.transaction(IsolationLevel::Serializable, &mut |nested| {
                    nested.blob_store().put("kept", b"kept")?;
                    insert(storage.as_ref(), kept)
                })?;
                let nested = storage.transaction(IsolationLevel::Serializable, &mut |nested| {
                    nested.blob_store().put("dropped", b"dropped")?;
                    insert(storage.as_ref(), dropped)?;
                    nested.blob_store().delete("restored")?;
                    Err(rolled_back())
                });
                assert!(nested.is_err(), "{backend:?}: nested level must roll back");
                txn.blob_store().put("after", b"after")?;
                txn.blob_store().delete("missing")?;
                assert!(
                    matches!(rx.try_recv(), Err(std::sync::mpsc::TryRecvError::Empty)),
                    "{backend:?}: blob changes must wait for the outer commit"
                );
                assert!(drained(&row_rx).is_empty(), "{backend:?}: rows must wait for the outer commit");
                Ok(())
            })
            .unwrap();
        let changes: Vec<_> = rx.try_iter().map(|c| (c.key, c.event, c.bytes)).collect();
        assert_eq!(
            changes,
            vec![
                ("outer".to_string(), BlobEvent::Put, Some(b"outer".to_vec())),
                ("kept".to_string(), BlobEvent::Put, Some(b"kept".to_vec())),
                ("after".to_string(), BlobEvent::Put, Some(b"after".to_vec())),
                ("missing".to_string(), BlobEvent::Delete, None),
            ],
            "{backend:?}: only committed blob changes must arrive, in write order"
        );
        assert_eq!(drained(&row_rx), vec![outer, kept], "{backend:?}: nested rollback must drop only its own row");
        assert!(fx.storage.blob_store().get("dropped").unwrap().is_none(), "{backend:?}");
        assert_eq!(fx.storage.blob_store().get("restored").unwrap(), Some(b"seed".to_vec()), "{backend:?}");
    }
}
