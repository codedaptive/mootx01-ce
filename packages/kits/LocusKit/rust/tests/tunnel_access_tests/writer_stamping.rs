// codechi:test zit
//! Every tunnel writer stamps the tier through the one helper.

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use uuid::Uuid;

use super::support::*;

fn tier_of(store: &InMemoryDrawerStore, id: &str) -> i64 {
    (store.get_tunnel(id).unwrap().unwrap_or_else(|| panic!("{id}: no tunnel")).adjective_bitmap >> 6) & 63
}

/// Every tunnel writer stamps through the one helper (LOCUSKIT_SPEC
/// § FACT_SOURCE_REGRADE, Receiver, The local tunnel writers). Each
/// writer files a tunnel to an endpoint at off-tier raw 20, which only the
/// helper reads up to restricted; a writer that skipped the helper would store
/// raw 20 or no tier at all.
#[test]
fn every_tunnel_writer_stamps_through_the_helper() {
    use locus_kit::drawer_operational::DrawerFeatureFlags;
    // The supersession cascade (`add_drawer`): v1 is off-tier, v2 normal.
    let (storage, store) = store_with_storage();
    let v1 = drawer_at_raw(&storage, &store, 20);
    let lineage = store.get_drawer(&v1).unwrap().unwrap().lineage_id;
    let v2 = Uuid::new_v4().to_string();
    let mut d = Drawer::new(&v2, "the next version", &Uuid::new_v4().to_string(), "test-agent", NOW + 1, "test-v1");
    d.udc_code = "004".to_string();
    d.lineage_id = lineage;
    store.add_drawer(&d, NOW + 1).unwrap();
    assert_eq!(tier_of(&store, &format!("supersedes:{v2}:{v1}")), 32, "cascade");

    // The capture batch (`insert_capture_batch`).
    let (storage, store) = store_with_storage();
    let v1 = drawer_at_raw(&storage, &store, 20);
    let lineage = store.get_drawer(&v1).unwrap().unwrap().lineage_id;
    let v2 = Uuid::new_v4().to_string();
    let mut d = Drawer::new(&v2, "the batch version", &Uuid::new_v4().to_string(), "test-agent", NOW + 1, "test-v1");
    d.udc_code = "004".to_string();
    d.lineage_id = lineage;
    store.insert_capture_batch(&[d], NOW + 1).unwrap();
    assert_eq!(tier_of(&store, &format!("supersedes:{v2}:{v1}")), 32, "capture batch");

    // Consolidation: one off-tier constituent, a normal vague item.
    let vague_of = |lineage: Option<Uuid>| {
        let mut v = Drawer::new(&Uuid::new_v4().to_string(), "vague cluster", &Uuid::new_v4().to_string(),
            "test-agent", NOW, "test-v1");
        v.udc_code = "004".to_string();
        v.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE;
        if let Some(l) = lineage { v.lineage_id = l; }
        v
    };
    let (storage, store) = store_with_storage();
    let odd = drawer_at_raw(&storage, &store, 20);
    let (c2, c3) = (drawer(&store, 0), drawer(&store, 0));
    let vague = vague_of(None);
    store.consolidate_transactionally(&vague, &[&odd, &c2, &c3], "test-agent", NOW).unwrap();
    assert_eq!(tier_of(&store, &format!("_consolidated_from:{}:{odd}", vague.id)), 32, "consolidation");
    assert_eq!(tier_of(&store, &format!("_consolidated_from:{}:{c2}", vague.id)), 0, "consolidation control");

    // The fold-in: the supersedes tunnel takes the prior vague item's higher
    // tier, and the off-tier constituent is read up.
    let (storage, store) = store_with_storage();
    let odd = drawer_at_raw(&storage, &store, 20);
    let (c2, c3) = (drawer(&store, 0), drawer(&store, 0));
    let mut prior = vague_of(None);
    prior.adjective_bitmap = 48 << 6;
    store.add_drawer(&prior, NOW).unwrap();
    let v2 = vague_of(Some(prior.lineage_id));
    store.fold_in_transactionally(&v2, &prior.id, &[&odd, &c2, &c3], "test-agent", NOW + 1).unwrap();
    assert_eq!(tier_of(&store, &format!("supersedes:{}:{}", v2.id, prior.id)), 48, "fold-in supersedes");
    assert_eq!(tier_of(&store, &format!("_consolidated_from:{}:{odd}", v2.id)), 32, "fold-in constituent");

    // The restamp keeps the endpoints' tier as its floor.
    let (storage, store) = store_with_storage();
    let odd = drawer_at_raw(&storage, &store, 20);
    let mut t = tunnel("restamped-floor", 0);
    t.target_drawer_id = Some(odd);
    store.add_tunnel(&t).unwrap();
    store.stamp_tunnel_adjective_bitmap("restamped-floor", 16 << 6).unwrap();
    assert_eq!(tier_of(&store, "restamped-floor"), 32, "restamp");
    // ...and the tunnel's own stored tier: a room-level secret tunnel stays secret.
    store.add_tunnel(&tunnel("restamped-secret", 48 << 6)).unwrap();
    store.stamp_tunnel_adjective_bitmap("restamped-secret", 16 << 6).unwrap();
    assert_eq!(tier_of(&store, "restamped-secret"), 48, "restamp keeps the stored tier");
    // A public restamp the stored-tier floor makes secret is the I-22 pair:
    // refused, nothing written.
    assert_refused(store.stamp_tunnel_adjective_bitmap("restamped-secret", 32 << 12), 32 << 12, "I-22");
    assert_eq!(store.get_tunnel("restamped-secret").unwrap().unwrap().adjective_bitmap, 48 << 6, "kept");
}
