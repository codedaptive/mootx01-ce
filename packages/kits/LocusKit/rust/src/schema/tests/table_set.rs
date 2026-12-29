// codechi:test zut
use super::super::*;

/// Tables in the declared order. Must stay identical to the other port's declaration.
/// `proposals` follows `kg_facts` (both noun tables). `keys` is the
/// encryption-key registry. `nodes` is the node-tree integrity
/// containment tree. `erasure_ledger` is the NT-L4 append-only
/// erasure record. `snapshot_registry` and `snapshot_attestations`
/// are the NT-L3 Part 3 snapshot tables. `encoder_models` is the v19
/// span-encoder registry. `fact_extractor_models` is the v20
/// fact-extractor registry. 19 tables total.
#[test]
fn table_count_and_order() {
    let names: Vec<String> = schema().tables.iter().map(|t| t.name.clone()).collect();
    assert_eq!(
        names,
        vec![
            "drawers",
            "tunnels",
            "diary",
            "manifest",
            "kg_facts",
            "proposals",
            "associations",
            "learned_references",
            "source_catalog",
            "node_bundles",
            "container_fingerprints",
            "recall_trace",
            "keys",
            "nodes",
            "erasure_ledger",
            "snapshot_registry",
            "snapshot_attestations",
            "encoder_models",
            "fact_extractor_models",
        ]
    );
}
