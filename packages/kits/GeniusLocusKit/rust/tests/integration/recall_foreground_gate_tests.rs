use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;

#[test]
fn recall_holds_the_foreground_gate_only_in_the_client_form() {
    let mut coord = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(1_700_000_000_000, None).expect("store"));
    let handle = coord
        .open(store as Arc<dyn DrawerStore>, OwnerCredentials::new("foreground-gate"), 0, 100)
        .expect("open");
    coord.recall_kg_facts(&handle).expect("client recall");
    let client = EstateCoordinator::take_foreground_busy_at_kg_fact_read();
    coord.recall_kg_facts_background(&handle).expect("background recall");
    let background = EstateCoordinator::take_foreground_busy_at_kg_fact_read();
    let rows = [
        ("the client form reads with the gate busy", client, Some(true)),
        ("the background form reads with the gate idle", background, Some(false)),
        ("the client form releases the gate when it returns", Some(coord.foreground_gate().is_busy()), Some(false)),
    ];
    for (row, observed, expected) in rows {
        assert_eq!(observed, expected, "{row}");
    }
}
