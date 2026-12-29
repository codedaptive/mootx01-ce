// codechi:test rit
use super::*;

// ── C2: the read-only engine registers its declarations ────────────────────

/// C2 (red until the read-only open registers its declarations). Over a migrated
/// attached SQLite estate with indexed content, `open_readonly` on a FRESH storage
/// instance wrapped in `RefusingStorage` must register every table it reads (the
/// attached profile, `VectorStore` and `VectorRepresentationClaims`, through
/// `open_existing`) and recall the same content IDs as the writable engine.
#[test]
fn readonly_open_on_a_fresh_instance_registers_its_declarations_and_recalls() {
    let scratch = ScratchDir::new("declared-reads-readonly");
    let path = scratch.file("estate.sqlite3");
    let estate = Uuid::new_v4();
    let source = content_source(&scratch);
    let expected = index_attached_estate(&path, estate, &source);

    let fresh = RefusingStorage::wrap(sqlite(&path, estate));
    let readonly = CorpusContentEngine::open_readonly(
        fresh,
        attached_configuration(),
        Arc::clone(&source),
        deterministic(),
    )
    .expect("read-only open on a fresh instance must register every table it reads");
    let recalled: Vec<String> = readonly
        .recall(QUERY, 10)
        .expect("read-only recall on a fresh instance must read only declared tables")
        .into_iter()
        .map(|hit| hit.id)
        .collect();
    assert_eq!(recalled, expected, "the read-only engine recalls what the writable engine recalls");
}
