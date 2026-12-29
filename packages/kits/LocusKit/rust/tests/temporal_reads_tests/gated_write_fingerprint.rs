// codechi:test rit
//! Gated writes store the uppercase-hashed fingerprint.

use locus_kit::drawer_fingerprint::uuid_text;
use locus_kit::drawer_fingerprint::EstateFingerprintFamilies;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;

use super::support::*;

/// A gated column write and a state flip store the fingerprint hashed in the
/// uppercase `uuid_text` form, as capture does (LOCUSKIT_SPEC § 5 B-7c): after
/// each, the stored fingerprint is the re-read row's under `uuid_text`
/// families, and not the one the lowercase estate text gives.
#[test]
fn gated_writes_store_the_uppercase_hashed_fingerprint() {
    use substrate_lib::row_state::RowVerb;
    use locus_kit::adjectives::State;
    // A fixed estate UUID with hex letters, so the two hash inputs always
    // differ: a store's own random estate UUID has none about once in 1.3
    // million opens, and the test would then fail on chance. The manifest
    // value is set, then the store reopened over the same storage, because
    // the estate identity is read once, at open.
    let storage = std::sync::Arc::new(persistence_kit::inmemory::InMemoryStorage::with_estate(
        uuid::Uuid::try_parse("c0ffee00-beef-4abc-9def-0123456789ab").unwrap(),
    ));
    InMemoryDrawerStore::with_storage(storage.clone(), EPOCH_NOW, None)
        .unwrap()
        .set_meta("estate_uuid", "c0ffee00-beef-4abc-9def-0123456789ab")
        .unwrap();
    let store = InMemoryDrawerStore::with_storage(storage, EPOCH_NOW, None).unwrap();
    let d = temporal_drawer("tr-gw", CONTENT_A, EPOCH_NOW);
    store.add_drawer(&d, EPOCH_NOW).unwrap();
    let raw = store.read_manifest().unwrap().estate_uuid;
    assert_eq!(raw, "c0ffee00-beef-4abc-9def-0123456789ab", "the seeded estate UUID");
    let uuid = uuid::Uuid::parse_str(&raw).unwrap();
    assert_ne!(uuid.to_string(), uuid_text(&uuid), "the seeded estate UUID carries hex letters");
    let upper = EstateFingerprintFamilies::new(uuid_text(&uuid));
    let lower = EstateFingerprintFamilies::new(uuid.to_string());
    let check = |what: &str| {
        let row = store.get_drawer(&d.id).unwrap().unwrap();
        let stored = store.fingerprints_captured_in(EPOCH_NOW, EPOCH_NOW).unwrap();
        assert_eq!(stored, vec![upper.fingerprint(&row)], "{what}: the stored fingerprint is uppercase-hashed");
        assert_ne!(stored, vec![lower.fingerprint(&row)], "{what}: not the lowercase-hashed one");
    };
    let adjective = store.get_drawer(&d.id).unwrap().unwrap().adjective_bitmap;
    store.mutate_adjective(&d.id, (adjective & !(63 << 6)) | 16 << 6, "bilby", None, EPOCH_NOW + 1).unwrap();
    check("gated adjective write");
    store.mutate_state(&d.id, State::Withdrawn, RowVerb::Retract, "bilby", None, EPOCH_NOW + 2).unwrap();
    check("state flip");
}
