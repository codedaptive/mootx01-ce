// codechi:test zit
//! Every change reaches a slow subscriber, past 1,024 changes (R-256 item 1).

use persistence_kit::IsolationLevel;
use uuid::Uuid;

use super::delivery_support::{R256_CHANGES, read_up_to};
use super::support::{BACKENDS, fixture, insert, observe};

// ─── R-256 item 1: every change reaches a slow subscriber ───────────────────
//
// Every observer stream delivers every change, however late it is read. The
// channels are unbounded in both ports and hold all of them until read.

/// R-256 item 1. Swift twin: `oneTransactionOf1100InsertsDeliversEveryChange`.
///
/// One transaction of 1,100 inserts is one commit. The subscriber reads only
/// after `transaction` returns, so every change waits in its channel; all 1,100
/// must arrive, in insert order.
#[test]
fn one_transaction_of_1100_inserts_delivers_every_change() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        let rx = observe(&fx.storage);
        let storage = fx.storage.clone();
        let ids: Vec<Uuid> = (0..R256_CHANGES).map(|_| Uuid::new_v4()).collect();
        fx.storage
            .transaction(IsolationLevel::Serializable, &mut |_| {
                for id in &ids {
                    insert(storage.as_ref(), *id)?;
                }
                Ok(())
            })
            .unwrap();
        let changes = read_up_to(&rx, ids.len());
        assert_eq!(
            changes.len(),
            ids.len(),
            "{backend:?}: delivered {} of {} changes",
            changes.len(),
            ids.len()
        );
        let in_order = changes.iter().zip(&ids).all(|(c, id)| c.row_key == Some(*id));
        assert!(in_order, "{backend:?}: the delivered keys must be the inserted keys, in insert order");
    }
}

/// R-256 item 1, blob side. Swift twin: `blobChangesBeyond1024AreAllDelivered`.
///
/// One transaction of 1,100 blob puts is one commit. The subscriber reads only
/// after `transaction` returns, so every blob change waits in its channel; all
/// 1,100 must arrive, in put order. Both backends.
#[test]
fn blob_changes_beyond_1024_are_all_delivered() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        let rx = fx.storage.observer().observe_blobs();
        let keys: Vec<String> =
            (0..R256_CHANGES).map(|_| format!("r256-{}", Uuid::new_v4().simple())).collect();
        fx.storage
            .transaction(IsolationLevel::Serializable, &mut |txn| {
                for key in &keys {
                    txn.blob_store().put(key, b"payload")?;
                }
                Ok(())
            })
            .unwrap_or_else(|e| panic!("{backend:?}: committed transaction failed: {e:?}"));
        let changes = read_up_to(&rx, keys.len());
        assert_eq!(
            changes.len(),
            keys.len(),
            "{backend:?}: delivered {} of {} blob changes",
            changes.len(),
            keys.len()
        );
        let in_order = changes.iter().zip(&keys).all(|(c, key)| &c.key == key);
        assert!(in_order, "{backend:?}: the delivered blob keys must be the put keys, in put order");
    }
}
