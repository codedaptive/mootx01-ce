// codechi:test zut
use std::collections::{BTreeMap, BTreeSet};

use super::ConvergeDebtLedger;

const VECTOR: &[u8] = br#"{"owed":{"ssc-facts-backfill":["facts-pass","keyword-reindex"]},"version":1}"#;

fn vector_owed() -> BTreeMap<String, BTreeSet<String>> {
    BTreeMap::from([("ssc-facts-backfill".to_owned(), BTreeSet::from(["keyword-reindex".to_owned(), "facts-pass".to_owned()]))])
}

#[test]
fn encode_is_compact_sorted_and_versioned() {
    let rows: [(&str, BTreeMap<String, BTreeSet<String>>, &[u8]); 2] = [
        ("one step", vector_owed(), VECTOR),
        ("empty", BTreeMap::new(), br#"{"owed":{},"version":1}"#),
    ];
    for (row, owed, expected) in rows {
        assert_eq!(ConvergeDebtLedger::encode(&owed), expected, "row: {row}");
    }
}

#[test]
fn decode_reads_version_one_and_refuses_the_rest() {
    assert_eq!(ConvergeDebtLedger::decode(None), Ok(BTreeMap::new()), "row: no file");
    assert_eq!(ConvergeDebtLedger::decode(Some(VECTOR)), Ok(vector_owed()), "row: vector");
    let unreadable = [
        r#"{"owed":{"a":["x"]},"version":2}"#,
        "not json",
        "",
        r#"{"version":1}"#,
        r#"{"owed":{"a":"x"},"version":1}"#,
        r#"{"owed":{"a":[1]},"version":1}"#,
        r#"{"owed":{"a":["x"]}}"#,
    ];
    for text in unreadable {
        let error = ConvergeDebtLedger::decode(Some(text.as_bytes())).expect_err(text);
        assert!(error.starts_with("upgrade-owed.json is unreadable: "), "row {text:?}: {error}");
    }
}
