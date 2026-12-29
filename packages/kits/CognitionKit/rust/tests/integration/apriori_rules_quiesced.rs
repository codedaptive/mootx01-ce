//! AprioriRules surfaces a quiesced estate's mining refusal as an error,
//! never empty rules. Swift rethrows GLK's estateQuiesced unchanged; Rust wraps
//! it in a substrate error (K-19). This is an integration test because the
//! recipe uses a real EstateCoordinator over an in-memory drawer store.

use std::sync::Arc;

use cognition_kit::{run_apriori_rules, RecipeRunError};
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::{CaptureChannel, ContentKind};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use substrate_ml::apriori_mining::AprioriThresholds;

const NOW: i64 = 1_700_000_000;

#[test]
fn apriori_rules_quiesced_mine_is_error_not_empty_rules() {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord.open(store, OwnerCredentials::new("owner"), 0, 100).unwrap();

    for _ in 0..4 {
        for (room, kind, channel) in [
            ("study", ContentKind::Prose, CaptureChannel::Typed),
            ("work", ContentKind::Code, CaptureChannel::Voiced),
        ] {
            let mut frame = CaptureFrame::new(
                "content", channel, room, LatticeAnchor::udc("0"), "test", "test-v1",
            );
            frame.kind = kind;
            coord.capture(&h, frame, NOW).unwrap();
        }
    }

    coord.quiesce(&h).unwrap();
    match run_apriori_rules(&coord, &h, AprioriThresholds::new(0.1, 0.1, 0.5, 3)) {
        Err(RecipeRunError::Substrate(e)) => {
            assert_eq!(e.operation, "mine_apriori_rules");
            assert!(e.detail.contains("EstateQuiesced"), "unexpected detail: {}", e.detail);
        }
        other => panic!("a refused mine must be an error, never empty rules: {other:?}"),
    }
}
