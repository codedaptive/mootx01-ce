// codechi:test rit
//! The provenance a memory-tool create stores on its drawer.

use super::support::{create_file, with_memory_enabled};

// --- Create provenance ---

#[test]
fn create_stores_provenance() {
    use locus_kit::provenance::{Channel, Confirmation, SourceType};
    with_memory_enabled(|registry| {
        create_file(registry, "/memories/prov.txt", "provenance body");
        let coord = registry.coord.lock().unwrap();
        let stored: Vec<_> = coord.all_drawers(&registry.default.handle).unwrap()
            .into_iter().filter(|d| d.content == "provenance body").collect();
        assert_eq!(stored.len(), 1, "one drawer must hold the created body");
        assert_eq!(stored[0].confirmation(), Confirmation::Unconfirmed);
        assert_eq!(stored[0].channel(), Channel::McpAgent);
        assert_eq!(stored[0].source_type(), SourceType::Imported);
    });
}
