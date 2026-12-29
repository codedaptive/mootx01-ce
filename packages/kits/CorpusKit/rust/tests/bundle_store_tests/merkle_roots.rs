// codechi:test zit
use super::*;

#[test]
fn corpus_merkle_root_empty_before_insert() {
    let store = make_store();
    let root = store.corpus_merkle_root("nonexistent").expect("query");
    assert_eq!(root, MerkleRoot::EMPTY);
}

#[test]
fn corpus_merkle_root_updates_after_insert() {
    let _guard = shared_lock();
    let store = make_store();
    let c1 = sample_chunk("src-merkle", 0, "alpha", 1);
    store.insert(&[c1], FILED_MILLIS).expect("insert");
    let root1 = store.corpus_merkle_root("src-merkle").expect("query");
    // After inserting one chunk, the root is no longer empty.
    assert_ne!(root1, MerkleRoot::EMPTY);

    // Insert a second chunk into the same source — root changes.
    let c2 = sample_chunk("src-merkle", 10, "beta", 2);
    store.insert(&[c2], FILED_MILLIS).expect("insert");
    let root2 = store.corpus_merkle_root("src-merkle").expect("query");
    assert_ne!(root2, MerkleRoot::EMPTY);
    assert_ne!(root2, root1, "root must change when a chunk is added");
}

#[test]
fn corpus_merkle_root_differs_per_source() {
    let _guard = shared_lock();
    let store = make_store();
    let c1 = sample_chunk("src-X", 0, "hello", 1);
    let c2 = sample_chunk("src-Y", 0, "world", 2);
    store.insert(&[c1, c2], FILED_MILLIS).expect("insert");
    let root_x = store.corpus_merkle_root("src-X").expect("query");
    let root_y = store.corpus_merkle_root("src-Y").expect("query");
    assert_ne!(root_x, MerkleRoot::EMPTY);
    assert_ne!(root_y, MerkleRoot::EMPTY);
    assert_ne!(root_x, root_y, "different corpora must have different roots");
}

#[test]
fn global_corpus_merkle_root_reflects_all_corpora() {
    let _guard = shared_lock();
    let store = make_store();
    let empty_global = store.global_corpus_merkle_root().expect("global");
    assert_eq!(empty_global, MerkleRoot::EMPTY);

    let c1 = sample_chunk("src-G1", 0, "data", 1);
    store.insert(&[c1], FILED_MILLIS).expect("insert");
    let global1 = store.global_corpus_merkle_root().expect("global");
    assert_ne!(global1, MerkleRoot::EMPTY);

    // Adding a chunk to a different source changes the global root.
    let c2 = sample_chunk("src-G2", 0, "more", 2);
    store.insert(&[c2], FILED_MILLIS).expect("insert");
    let global2 = store.global_corpus_merkle_root().expect("global");
    assert_ne!(global2, global1, "global root must change when a new corpus is added");
}
