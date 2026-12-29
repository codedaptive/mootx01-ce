use super::*;

#[test]
fn single_real_one_table_digest_matches_vector() {
    let (rows, digest) = single_value_digest(Value::Real(1.0));
    assert_eq!(rows, 1);
    assert_eq!(hex16(digest), "8bc957f02a382bbe", "table t holding REAL 1.0");
}

#[test]
fn single_integer_one_table_digest_matches_vector() {
    let (rows, digest) = single_value_digest(Value::Integer(1));
    assert_eq!(rows, 1);
    assert_eq!(hex16(digest), "fe80eb3f577ffe6b", "table t holding INTEGER 1");
}

#[test]
fn single_text_one_table_digest_matches_vector() {
    let (rows, digest) = single_value_digest(Value::Text("1".into()));
    assert_eq!(rows, 1);
    assert_eq!(hex16(digest), "deb07a62022a3042", "table t holding TEXT '1'");
}

#[test]
fn single_blob_0x31_table_digest_matches_vector() {
    let (rows, digest) = single_value_digest(Value::Blob(vec![0x31]));
    assert_eq!(rows, 1);
    assert_eq!(hex16(digest), "ed86ad8fbcf96401", "table t holding BLOB x'31'");
}

#[test]
fn single_null_table_digest_matches_vector() {
    let (rows, digest) = single_value_digest(Value::Null);
    assert_eq!(rows, 1);
    assert_eq!(hex16(digest), "bfb11a5dc0bac024", "table t holding NULL");
}

#[test]
fn five_single_value_tables_have_pairwise_distinct_digests() {
    let values = [
        Value::Real(1.0),
        Value::Integer(1),
        Value::Text("1".into()),
        Value::Blob(vec![0x31]),
        Value::Null,
    ];
    let digests: Vec<String> = values
        .into_iter()
        .map(|v| hex16(single_value_digest(v).1))
        .collect();
    for i in 0..digests.len() {
        for j in (i + 1)..digests.len() {
            assert_ne!(digests[i], digests[j], "tables {i} and {j} share a digest");
        }
    }
}

#[test]
fn real_one_and_integer_one_have_different_digests() {
    let real = single_value_digest(Value::Real(1.0)).1;
    let integer = single_value_digest(Value::Integer(1)).1;
    assert_ne!(real, integer, "REAL 1.0 must not fold the same as INTEGER 1");
}

#[test]
fn text_one_and_blob_0x31_have_different_digests() {
    let text = single_value_digest(Value::Text("1".into())).1;
    let blob = single_value_digest(Value::Blob(vec![0x31])).1;
    assert_ne!(text, blob, "TEXT '1' must not fold the same as BLOB x'31'");
}
