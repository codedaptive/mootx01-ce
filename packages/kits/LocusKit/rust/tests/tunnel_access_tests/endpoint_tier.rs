// codechi:test zit
//! `add_tunnel` takes the highest tier of the caller's bitmap and its endpoint drawers.

use locus_kit::drawer_store::DrawerStore;
use uuid::Uuid;

use super::support::*;

/// Each case pins the stored tier the highest-endpoint rule gives. The expected
/// tiers match the Swift twin (`addTunnelTakesTheEndpointDrawersTier`), so both
/// ports file the same.
#[test]
fn add_tunnel_takes_the_highest_tier_of_its_endpoint_drawers() {
    let (storage, store) = store_with_storage();
    let elevated = drawer(&store, 16);
    let restricted = drawer(&store, 32);
    let off_tier_20 = drawer_at_raw(&storage, &store, 20);
    let off_tier_40 = drawer_at_raw(&storage, &store, 40);
    // (source, target, caller's bitmap, stored tier)
    let cases: [(Option<String>, Option<String>, i64, i64); 7] = [
        (Some(elevated.clone()), Some(restricted.clone()), 0, 32),
        // A tunnel marked secret to an elevated drawer stays secret.
        (Some(elevated.clone()), None, 48 << 6, 48),
        // A named drawer that is not held adds nothing; the caller's tier stays.
        (Some(Uuid::new_v4().to_string()), None, 32 << 6, 32),
        // A room-level tunnel keeps the caller's tier.
        (None, None, 32 << 6, 32),
        // An off-tier endpoint is read up: raw 20 is restricted, raw 40 secret.
        (Some(off_tier_20.clone()), None, 0, 32),
        (None, Some(off_tier_40.clone()), 16 << 6, 48),
        (Some(elevated.clone()), Some(off_tier_20.clone()), 0, 32),
    ];
    for (index, (source, target, adjective, tier)) in cases.into_iter().enumerate() {
        let id = format!("tier-{index}");
        let mut t = tunnel(&id, adjective | 5 << 18);
        t.source_drawer_id = source;
        t.target_drawer_id = target;
        store.add_tunnel(&t).unwrap();
        let stored = store.get_tunnel(&id).unwrap().unwrap().adjective_bitmap;
        assert_eq!((stored >> 6) & 63, tier, "case {index}: tier");
        assert_eq!(stored & !(63 << 6), 5 << 18, "case {index}: every other bit kept");
    }
}
