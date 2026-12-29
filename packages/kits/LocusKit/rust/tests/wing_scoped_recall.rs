// codechi:test zit
//! Gate for the scope-first candidate load (LOCUSKIT_SPEC B-11a).
//! 300 drawers in wing `beta` filed after one drawer in wing `alpha`: the
//! estate-wide newest-first scan (256 candidates) never reaches the alpha
//! drawer, so a wing-scoped recall must load the wing's own drawers instead.

use std::sync::Arc;

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;

const NOW: i64 = 1_700_000_000_000;

fn frame(content: &str, wing: &str, room: &str) -> CaptureFrame {
    let mut f = CaptureFrame::new(
        content, CaptureChannel::Typed, room, LatticeAnchor::udc("0"), "test-agent", "test-embed-v1");
    f.wing = Some(wing.to_string());
    f
}

#[test]
fn wing_scoped_recall_loads_the_wings_drawers_not_the_newest_scan() {
    let store: Arc<InMemoryDrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("store"));
    let estate = Estate::create(store as Arc<dyn DrawerStore>, OwnerCredentials::new("owner"), None)
        .expect("estate");
    let alpha = estate.capture(frame("the one alpha drawer", "alpha", "notes"), NOW).expect("alpha");
    for i in 0..300i64 {
        estate.capture(frame("a beta drawer", "beta", "notes"), NOW + 1 + i).expect("beta");
    }
    // Unscoped: the newest-first scan is bounded and the alpha drawer is past it.
    let unscoped = estate.recall(RecallFrame::new(vec![Filter::Unconfirmed]), NOW + 10_000).collect_all();
    assert!(!unscoped.iter().any(|d| d.id == alpha.id), "the bounded unscoped scan does not reach alpha");
    // Scoped to alpha: the wing's own drawer is the candidate set.
    let scoped = estate
        .recall(RecallFrame::new(vec![Filter::Unconfirmed, Filter::InWing("alpha".to_string())]), NOW + 10_000)
        .collect_all();
    assert_eq!(scoped.len(), 1);
    assert_eq!(scoped[0].id, alpha.id);
    // Scoped inside an All, with the room named too.
    let scoped_room = estate
        .recall(RecallFrame::new(vec![Filter::All(vec![
            Filter::Unconfirmed, Filter::InWing("alpha".to_string()), Filter::InRoom("notes".to_string())])]), NOW + 10_000)
        .collect_all();
    assert_eq!(scoped_room.len(), 1);
    // Scoped to beta: every beta drawer, not a 256 slice.
    let beta = estate
        .recall(RecallFrame::new(vec![Filter::Unconfirmed, Filter::InWing("beta".to_string())]), NOW + 10_000)
        .collect_all();
    assert_eq!(beta.len(), 300);
    assert!(!beta.iter().any(|d| d.id == alpha.id));
}
