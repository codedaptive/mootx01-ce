// codechi:test zit
// Pins lookup precedence, uppercase folding and classification vectors; lowercase
// WordClass wire values and round trips; bundled minimum OS and lowercase entries;
// and seed visibility without a live-table version bump. The classification
// vectors are fixtures/word_class_vectors.json, which WordClassContractTests.swift
// also reads.
// verb_precedes_noun_for_token_in_both_sets, uppercase_table_noun_folds_to_noun,
// word_class_vectors_match and seed_leaves_table_version_unchanged each hold
// exclusive_lock because each swaps or seeds the live table; the guard restores
// the entry table on drop.

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use lattice_lib::word_class_table::{
    global_table, seed_global_table, swap_global_table, table_version, word_class,
    word_class_no_record, WordClassTable, WordClassTableCache, BUNDLED_TABLE_JSON,
};
use lattice_lib::WordClass;

/// One vector of fixtures/word_class_vectors.json.
#[derive(serde::Deserialize)]
struct WordClassVector {
    id: String,
    input: String,
    expected: WordClass,
}

#[derive(serde::Deserialize)]
struct WordClassVectorFile {
    schema_version: String,
    vectors: Vec<WordClassVector>,
}

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn verb_precedes_noun_for_token_in_both_sets() {
    let _lock = crate::serial::exclusive_lock();
    swap_global_table(WordClassTableCache::from_json(BUNDLED_TABLE_JSON).expect("bundled table"));
    let table = global_table();
    assert!(table.noun_set.contains("run"));
    assert!(table.verb_set.contains("run"));
    assert_eq!(word_class("run"), WordClass::Verb);
}

#[test]
fn uppercase_table_noun_folds_to_noun() {
    let _lock = crate::serial::exclusive_lock();
    swap_global_table(WordClassTableCache::from_json(BUNDLED_TABLE_JSON).expect("bundled table"));
    assert_eq!(word_class("Dinner"), WordClass::Noun);
}

#[test]
fn word_class_vectors_match() {
    let _lock = crate::serial::exclusive_lock();
    swap_global_table(WordClassTableCache::from_json(BUNDLED_TABLE_JSON).expect("bundled table"));
    // The shared fixture, also read by the Swift twin, pins table nouns and verbs,
    // verb-before-noun, uppercase folding, novel digit to HMM other, and the
    // empty short-circuit.
    let file: WordClassVectorFile = serde_json::from_slice(include_bytes!(
        "fixtures/word_class_vectors.json"
    ))
    .expect("word_class_vectors.json must parse");
    assert_eq!(file.schema_version, "1");
    assert_eq!(file.vectors.len(), 9, "word_class_vectors.json must carry its 9 vectors");
    // word_class_no_record keeps novel z0rp out of SHARED_NOVEL_CACHE, whose counts other tests compare.
    let failures: Vec<_> = file
        .vectors
        .iter()
        .filter_map(|v| {
            let actual = word_class_no_record(&v.input);
            (actual != v.expected)
                .then(|| format!("{}: expected {:?}, got {actual:?}", v.id, v.expected))
        })
        .collect();
    assert!(failures.is_empty(), "vector failures: {failures:?}");
}

#[test]
fn word_class_raw_values_are_stable_lowercase() {
    let values: Vec<_> = [WordClass::Noun, WordClass::Verb, WordClass::Other]
        .iter()
        .map(|value| serde_json::to_value(value).expect("encode class"))
        .collect();
    assert_eq!(
        values,
        vec![
            serde_json::json!("noun"),
            serde_json::json!("verb"),
            serde_json::json!("other")
        ]
    );
}

#[test]
fn word_class_serializes_to_lowercase_json() {
    assert_eq!(
        serde_json::to_string(&WordClass::Noun).expect("encode noun"),
        "\"noun\""
    );
}

#[test]
fn word_class_decodes_from_lowercase_json() {
    assert_eq!(
        serde_json::from_str::<WordClass>("\"verb\"").expect("decode verb"),
        WordClass::Verb
    );
}

#[test]
fn word_class_codable_round_trips_every_case() {
    let values = [WordClass::Noun, WordClass::Verb, WordClass::Other];
    let failures: Vec<_> = values
        .iter()
        .filter(|value| {
            let encoded = serde_json::to_string(value).expect("encode class");
            let decoded: WordClass = serde_json::from_str(&encoded).expect("decode class");
            decoded != **value
        })
        .collect();
    assert!(failures.is_empty(), "round-trip failures: {failures:?}");
}

#[test]
fn bundled_table_min_os_version_is_pinned() {
    let table: WordClassTable = serde_json::from_slice(BUNDLED_TABLE_JSON).expect("bundled table");
    assert_eq!(table.min_os_version, "17.0");
}

#[test]
fn bundled_table_entries_are_lowercase() {
    let table: WordClassTable = serde_json::from_slice(BUNDLED_TABLE_JSON).expect("bundled table");
    let non_lowercase: Vec<_> = table
        .nouns
        .iter()
        .chain(&table.verbs)
        .filter(|entry| **entry != entry.to_lowercase())
        .collect();
    assert!(
        non_lowercase.is_empty(),
        "non-lowercase entries: {non_lowercase:?}"
    );
}

// Rust only: Swift seeds the live table in a lazy static initializer
// (Sources/LatticeLib/WordClassTableCache.swift) with no callable
// seed, and only swap bumps WordClassTableCache.version.
// Compare versions only inside the guard window: its restore swap bumps the
// version on drop.
#[test]
fn seed_leaves_table_version_unchanged() {
    let _lock = crate::serial::exclusive_lock();
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "lattice_seed_contract_{}_{}",
        std::process::id(),
        nonce
    ));
    fs::create_dir(&root).expect("create temp root");
    let _temp = TempDir(root.clone());
    let artifact = root.join("WordClassTable.json");
    let quarantine = root.join("quarantine");
    let mut table: serde_json::Value =
        serde_json::from_slice(BUNDLED_TABLE_JSON).expect("bundled table");
    let extra_noun = "seedcontractuniquenoun";
    let nouns = table["nouns"].as_array_mut().expect("nouns array");
    assert!(!nouns.iter().any(|noun| noun == extra_noun));
    nouns.push(serde_json::json!(extra_noun));
    fs::write(&artifact, serde_json::to_vec(&table).expect("encode artifact"))
        .expect("write artifact");
    let v0 = table_version();
    seed_global_table(&artifact, &quarantine);
    assert!(global_table().noun_set.contains(extra_noun));
    assert_eq!(table_version(), v0);
}
