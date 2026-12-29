// codechi:test rit
// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).
// The retained `Provenance` storage and the coordinator's storage are one cache: a cached
// read is proven, then the coordinator's write is seen through it.

use std::sync::Arc;

use genius_locus_kit::EstateLifetime;
use persistence_kit::cache_config::EstateCacheConfig;
use persistence_kit::storage::Storage;

use super::support::{remove_key_backup, TEST_NOW_SECS};
use crate::admin_payloads::EstateAdminRequest;
use crate::estate_admin::EstateAdmin;

/// The `firstSeen` fixture, an epoch-ms instant: any fixed value works, it only has to round-trip.
const FIRST_SEEN_MS: i64 = 1_700_000_000_000;

#[test]
fn sqlite_cached_read_sees_write_from_other_path() {
    use persistence_kit::sqlite::SqliteStorage;
    use persistence_kit::{Column, StoragePredicate, TypedValue};
    use std::collections::BTreeMap;
    use std::time::Duration;

    // Pin the storage provision retains in Provenance to the coordinator's
    // live DrawerStore storage. Reads use backing_storage; writes use the
    // coordinator's inventory_snapshot_storage seam, not a test-built store.
    // Unlike the Swift twin, use a UUID-keyed source_catalog row: Rust drawer
    // ids are lowercase Text, but only Eq(_, Uuid) enters the hot cache and
    // SQLite binds UUIDs uppercase, so a drawer lookup cannot prove a hit.
    // Bounded retries let asynchronous invalidation
    // settle; a stale "before" proves a hit before the coordinator writes "after".
    // The final "after" read needs no retry: the coordinator's update clears the
    // cached row synchronously on the same storage object the test reads through.
    // Run time is dominated by provisioning a cache-on SQLite estate; the
    // retry loop adds at most ten 20 ms settles (200 ms).
    let estates_dir = std::env::temp_dir()
        .join(format!("moot-mgr-rs-{}", uuid::Uuid::new_v4()));
    let mut admin = EstateAdmin::with_cache_config(
        estates_dir.to_string_lossy().into_owned(),
        estates_dir.join("identity"),
        EstateCacheConfig::new(true, 8 * 1024 * 1024, 2),
    )
    .with_lifetime(EstateLifetime::Ephemeral);
    let result = admin
        .provision(
            &EstateAdminRequest {
                estate_name: "SQLiteCacheScratch".to_string(),
                kind: "LocusOnly".to_string(),
                backend: "SQLite".to_string(),
                zoom_window_low: 1,
                zoom_window_high: 10,
                framework_profile: "KnowledgeWork".to_string(),
                sync_mode: "None".to_string(),
                owner: "cache-tests".to_string(),
            },
            TEST_NOW_SECS,
        )
        .expect("provision a cache-on SQLite estate");
    let estate_uuid = result.estate_uuid.expect("provision returns an estate UUID");
    let handle = admin.handle_for(&estate_uuid).expect("resolve provisioned estate");
    let retained = admin
        .backing_storage(&estate_uuid)
        .expect("Provenance retains the provisioned estate's storage");
    let coordinator_storage = admin
        .coordinator()
        .inventory_snapshot_storage(&handle)
        .expect("coordinator exposes the live estate's storage");
    assert!(
        Arc::ptr_eq(&retained, &coordinator_storage),
        "Provenance and the coordinator must share the provisioned estate's Storage Arc"
    );
    assert!(retained.configuration().cache_config.enabled);
    let coordinator_side = coordinator_storage.row_store();
    let retained_side = retained.row_store();
    let mut oob_config = retained.configuration().clone();
    oob_config.cache_config = EstateCacheConfig::disabled();
    let oob_storage = SqliteStorage::new(oob_config)
        .expect("open an uncached out-of-band connection to the same estate");
    locus_kit::schema::open_current(&oob_storage, true)
        .expect("register LocusKit's declarations on the out-of-band connection");
    let oob_side = oob_storage.row_store();
    let id = uuid::Uuid::new_v4();
    let predicate = StoragePredicate::Eq(
        Column::new("source_catalog", "id"),
        TypedValue::Uuid(id),
    );
    let before_value = TypedValue::Text("before".to_string());
    coordinator_side
        .insert(
            "source_catalog",
            BTreeMap::from([
                ("id".to_string(), TypedValue::Uuid(id)),
                ("kind".to_string(), TypedValue::Int(0)),
                ("handle".to_string(), before_value.clone()),
                ("addedBy".to_string(), TypedValue::Text("cache-test".to_string())),
                ("firstSeen".to_string(), TypedValue::Timestamp(FIRST_SEEN_MS)),
            ]),
        )
        .expect("insert source catalog row through the coordinator's storage");

    let mut cache_hit_proven = false;
    for attempt in 0..10 {
        let updated = coordinator_side
            .update(
                "source_catalog",
                BTreeMap::from([("handle".to_string(), before_value.clone())]),
                &predicate,
            )
            .expect("reset the row through the coordinator's storage");
        assert_eq!(updated, 1);
        std::thread::sleep(Duration::from_millis(20));
        let before = retained_side
            .query("source_catalog", Some(&predicate), &[], None, None)
            .expect("warm the Provenance storage's cache with a UUID equality lookup");
        assert_eq!(before.len(), 1);
        assert_eq!(before[0].values.get("handle"), Some(&before_value));

        let oob_value = TypedValue::Text(format!("oob-{attempt}"));
        let updated = oob_side
            .update(
                "source_catalog",
                BTreeMap::from([("handle".to_string(), oob_value.clone())]),
                &predicate,
            )
            .expect("change SQL without notifying the retained cache's observers");
        assert_eq!(updated, 1);
        let on_disk = oob_side
            .query("source_catalog", Some(&predicate), &[], None, None)
            .expect("confirm the out-of-band write reached SQL");
        assert_eq!(on_disk.len(), 1);
        assert_eq!(on_disk[0].values.get("handle"), Some(&oob_value));
        assert_eq!(
            on_disk[0].values.get("firstSeen"),
            Some(&TypedValue::Timestamp(FIRST_SEEN_MS)),
            "the out-of-band connection must decode source_catalog by LocusKit's declared types, so its reads go through a declared table (S-197)"
        );
        let cached = retained_side
            .query("source_catalog", Some(&predicate), &[], None, None)
            .expect("read through the retained cache after the out-of-band write");
        assert_eq!(cached.len(), 1);
        if cached[0].values.get("handle") == Some(&before_value) {
            cache_hit_proven = true;
            break;
        }
        assert_eq!(cached[0].values.get("handle"), Some(&oob_value));
    }
    assert!(
        cache_hit_proven,
        "the retained storage must prove a cache hit within ten attempts"
    );

    let after_value = TypedValue::Text("after".to_string());
    let updated = coordinator_side
        .update(
            "source_catalog",
            BTreeMap::from([("handle".to_string(), after_value.clone())]),
            &predicate,
        )
        .expect("update through the coordinator's storage after proving a cache hit");
    assert_eq!(updated, 1, "the coordinator must update the inserted row");
    let after = retained_side
        .query("source_catalog", Some(&predicate), &[], None, None)
        .expect("read through Provenance after the coordinator's update");
    assert_eq!(after.len(), 1);
    assert_eq!(
        after[0].values.get("handle"),
        Some(&after_value),
        "the Provenance storage's cache must see the coordinator's write"
    );

    drop(oob_side);
    drop(oob_storage);
    drop(coordinator_side);
    drop(retained_side);
    drop(coordinator_storage);
    drop(retained);
    drop(admin);
    std::fs::remove_dir_all(&estates_dir).expect("remove scratch SQLite estate");
    remove_key_backup(&estates_dir);
}
