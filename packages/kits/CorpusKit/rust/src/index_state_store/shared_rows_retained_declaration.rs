// codechi:test rit
// shared_rows_retained_declaration.rs: the test that the declared partial index carries the release sweep's predicate.

use super::*;

/// T6. The declared partial index carries the sweep's predicate, rendered
/// as literal SQL on both sides. `pub(crate)` keeps the predicate out of
/// reach of integration tests, so this check lives beside it.
#[test]
fn declared_index_predicate_is_the_sweep_predicate() {
    let decl = CorpusIndexStateStore::schema_declaration();
    let index = decl
        .indices
        .iter()
        .find(|index| index.name == "idx_corpus_index_state_shared_rows_retained")
        .expect("schema_declaration declares the shared-rows partial index");
    assert_eq!(index.table, "corpus_index_state");
    assert_eq!(index.columns, vec!["content_id".to_string()]);
    assert_eq!(
        index.predicate_sql().expect("render declared predicate"),
        Some(shared_rows_retained_predicate().literal_sql().expect("render sweep predicate")),
        "the index WHERE and the sweep's BitmaskAll must render the same literal SQL"
    );
}
