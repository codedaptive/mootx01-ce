// codechi:test zut
use super::super::*;

/// Drawer columns. Must stay identical to the other port's declaration.
#[test]
fn drawers_column_set() {
    let s = schema();
    let drawers = s.tables.iter().find(|t| t.name == "drawers").unwrap();
    let names: Vec<&str> = drawers.columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(
        names,
        vec![
            "id",
            "content",
            "parent_node_id",
            "sourceFile",
            "chunkIndex",
            "addedBy",
            "filedAt",
            "eventTime",
            "embeddingModelID",
            "tombstonedAt",
            "removedByBatch",
            "provenance",
            "adjectiveBitmap",
            "operationalBitmap",
            "lineageID",
            "udcCode",
            "udcFacets",
            "wikidataQID",
            "wikidataQidsSecondary",
            "ext",
            "keyID",
            "content_hash",
            "content_fingerprint",
            // SSC facts (v19): declared beside content_fingerprint.
            "ssc_facts",
            "subject",
            "subject_pipeline_version",
            "subject_at",
        ]
    );
}
