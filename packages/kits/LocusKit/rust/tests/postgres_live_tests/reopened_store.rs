// codechi:test zit
//! A store reopened from the same connection string is the same estate.

use std::sync::Arc;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_postgres::PostgresDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::OwnerCredentials;
use uuid::Uuid;
use super::support::{NOW, url, frame};

#[test]
fn live_reopened_store_is_the_same_estate() {
    let Some(url) = url() else { return };
    // The capture below appends an audit event to the shared estate. Holding
    // the process lock keeps it out of the live upgrade case's audit-log count.
    let _serial = crate::serial::global_lock();
    let (estate_uuid, drawer_id, content) = {
        let a = Arc::new(PostgresDrawerStore::from_connection_string(&url, NOW, None).expect("store A"));
        let estate = Estate::create(a.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new("owner"), None)
            .expect("estate");
        // Unique content: the database is shared with the other cases and with
        // earlier runs, so the drawer must be told apart from theirs.
        let content = format!("reopen drawer {}", Uuid::new_v4());
        let drawer = estate.capture(frame(&content, "reopen", "notes"), NOW).expect("capture");
        let estate_uuid = a.read_manifest().expect("manifest A").estate_uuid;
        (estate_uuid, drawer.id, content)
        // `estate` and `a` drop here: store A and its pool are gone before B opens.
    };
    assert!(!estate_uuid.is_empty(), "the manifest carries an estate uuid");
    assert_ne!(estate_uuid, Uuid::nil().to_string(), "the estate uuid is not the nil placeholder");

    let b = PostgresDrawerStore::from_connection_string(&url, NOW + 1, None).expect("store B");
    let reopened = b.read_manifest().expect("manifest B").estate_uuid;
    let drawer = b.get_drawer(&drawer_id).expect("get drawer").expect("drawer reads back by id");
    eprintln!("live_reopened_store_is_the_same_estate: ran on PostgreSQL, estate {reopened}, drawer {drawer_id}");
    assert_eq!(reopened, estate_uuid, "the reopened store is the same estate");
    assert_eq!(drawer.id, drawer_id);
    assert_eq!(drawer.content, content);
}
