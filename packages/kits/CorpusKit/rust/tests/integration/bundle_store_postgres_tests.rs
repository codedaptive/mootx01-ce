// BundleStore filing and metadata read-back on PostgreSQL.
use std::collections::BTreeMap;
use std::sync::Arc;

use corpus_kit::{BundleStore, Chunk};
use persistence_kit::{BackendConfiguration, EstateConfiguration, PostgresStorage, Storage};
use substrate_types::hlc::HLC;
use uuid::Uuid;

use crate::serial::shared_lock;

#[test]
#[ignore = "needs PERSISTENCEKIT_PG_URL"]
fn bundle_files_and_reads_back_on_postgres() {
    let url = std::env::var("PERSISTENCEKIT_PG_URL")
        .expect("PERSISTENCEKIT_PG_URL must name a scratch PostgreSQL server");
    let _guard = shared_lock();
    let storage: Arc<dyn Storage> = Arc::new(
        PostgresStorage::new(EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Postgresql {
                connection_string: url,
                pool_size: 1,
                connection_timeout_secs: 5.0,
                idle_timeout_secs: 30.0,
            },
        ))
        .expect("connect postgres"),
    );
    let store = BundleStore::open(storage).expect("open bundle store on postgres");
    let c = Chunk::new(
        Uuid::new_v4(), "src-PG", 0, "filed on postgres".len(), "filed on postgres",
        HLC { physical_time: 100, logical_count: 0, node_id: 1 },
        BTreeMap::from([("kind".into(), "test".into())]),
    );
    let inserted = store.insert(std::slice::from_ref(&c), 1_000_000).expect("a bundle files on postgres");
    assert_eq!(inserted.len(), 1);
    let fetched = store.get(c.id, None).expect("get").expect("must exist");
    assert_eq!(fetched.text, "filed on postgres");
    assert_eq!(fetched.metadata, c.metadata);
    eprintln!("bundle_files_and_reads_back_on_postgres: filed {} with metadata {:?}", fetched.id, fetched.metadata);
}
