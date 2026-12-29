// codechi:test zut
use std::sync::Arc;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::Storage;
use uuid::Uuid;
use super::support::{recording, wrappers};

#[test]
fn schema_ladder_base_is_the_bases_answer() {
    let in_memory: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let trait_default: Arc<dyn Storage> = recording(false, None);
    let mut mismatches = Vec::new();
    for (base_name, base, want) in [("InMemory", in_memory, true), ("trait default", trait_default, false)] {
        for (name, wrapper) in wrappers(&base) {
            let got = wrapper.schema_ladder_base().is_some();
            if got != want {
                mismatches.push(format!("{name} over {base_name}: got {got}, want {want}"));
            }
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
