// codechi:test rit
// G6: a new source and a new distinct backing are stamped CURRENT.

use std::sync::Arc;

use genius_locus_kit::coordinator::EstateKind;
use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::{EstateBackingStorage, EstateCoordinator};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::Storage;
use uuid::Uuid;

use super::support::{models, new_source, owner, params, stamp_of, token};

#[test]
fn g6_a_new_source_and_a_new_distinct_backing_are_stamped_current() {
    let (new_database, store, storage) = new_source();
    let backing: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let backing_token = token(backing.as_ref());
    let mut coord = EstateCoordinator::new();
    coord
        .provision(new_database, store, Arc::clone(&storage),
            Some(EstateBackingStorage { storage: Arc::clone(&backing), new_database: Some(backing_token) }), owner(),
            params(EstateKind::Glk), models())
        .expect("provision a new estate");
    assert_eq!(stamp_of(&storage), Some(EstateFormatVersion::CURRENT), "source stamp");
    assert_eq!(stamp_of(&backing), Some(EstateFormatVersion::CURRENT), "backing stamp");
}
