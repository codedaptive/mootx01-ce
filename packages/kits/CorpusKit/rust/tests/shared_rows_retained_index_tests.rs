// codechi:test rit
//! T1 of the shared-rows-retained partial index: the declaration's layout
//! signature, with no estate file. The on-disk cases T2..T6 are in the integration
//! program (`tests/integration/shared_rows_retained_index_tests.rs`); the shared
//! constants and the index's description are in `tests/shared_rows_retained_index/mod.rs`.

use corpus_kit::CorpusIndexStateStore;
use persistence_kit::{layout_signature_text, SchemaDeclaration, SchemaOperation};

#[test]
fn shared_rows_retained_index_hops() {
    for (schema, version, index_steps, meta_steps) in [
        (CorpusIndexStateStore::schema_declaration(), 5, vec![(4, 5)], vec![]),
    ] {
        assert_eq!(schema.version, version, "{}", schema.kit_id);
        let first_index_step = index_steps[0].0;
        let mut found_index = Vec::new();
        let mut found_meta = Vec::new();
        for step in schema.migrations.iter().filter(|step| step.from_version >= first_index_step) {
            match step.operations.as_slice() {
                [SchemaOperation::AddIndex(index)] => {
                    found_index.push((step.from_version, step.to_version));
                    let migrated = SchemaDeclaration { indices: vec![index.clone()], ..schema.clone() };
                    assert!(layout_signature_text(&migrated).lines().any(|line| line == SIGNATURE_LINE));
                }
                [SchemaOperation::CreateTable(table)] => {
                    assert_eq!(table.name, "corpus_provider_basis_meta", "{}", schema.kit_id);
                    found_meta.push((step.from_version, step.to_version));
                }
                other => panic!("unexpected step for {}: {other:?}", schema.kit_id),
            }
        }
        assert_eq!(found_index, index_steps, "{}", schema.kit_id);
        assert_eq!(found_meta, meta_steps, "{}", schema.kit_id);
        if !meta_steps.is_empty() {
            assert!(schema.migrations.iter().all(|step| step.from_version >= first_index_step));
        }
    }
}

use crate::shared_rows_retained_index::SIGNATURE_LINE;

#[test]
fn layout_signature_declares_shared_rows_retained_partial_index() {
    let decl = CorpusIndexStateStore::schema_declaration();
    assert_eq!(decl.version, 5);
    let text = layout_signature_text(&decl);
    assert!(
        text.lines().any(|line| line == SIGNATURE_LINE),
        "layout signature has no line {SIGNATURE_LINE:?}; got:\n{text}"
    );
}
