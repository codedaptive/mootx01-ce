// codechi:test rit
//! Tests: the dataset sort order (PERSISTENCEKIT_SPEC I-26).

use super::*;
use crate::types::Column;
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;
use super::predicate_compare::dataset_predicate_less;
use crate::predicate::OrderDirection;
use crate::schema::ColumnDeclaration;
use crate::types::ColumnType;
use std::cmp::Ordering;

/// Parse the shared fixture `Tests/Conformance/dataset_sort_order.tsv`
/// Values:
/// null "-", int decimal, float as its 16-hex-digit bit pattern, text as
/// "x" + UTF-8 bytes in hex. Rows are listed in ascending order.
fn fixture() -> Vec<(String, TypedValue)> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/Conformance/dataset_sort_order.tsv");
    let text = std::fs::read_to_string(path).expect("fixture readable");
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), 3, "fixture line: {line}");
            let v = match f[1] {
                "null" => TypedValue::Null,
                "int" => TypedValue::Int(f[2].parse().expect("int")),
                "float" => TypedValue::Float(f64::from_bits(u64::from_str_radix(f[2], 16).expect("bits"))),
                "text" => {
                    let hex = &f[2][1..];
                    let bytes: Vec<u8> = (0..hex.len())
                        .step_by(2)
                        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex"))
                        .collect();
                    TypedValue::Text(String::from_utf8(bytes).expect("utf8"))
                }
                other => panic!("unknown fixture type {other}"),
            };
            (f[0].to_string(), v)
        })
        .collect()
}

/// Every ordered pair compares as its fixture position says, so the order
/// is strict over the fixture.
#[test]
fn dataset_sort_order_fixture() {
    let rows = fixture();
    assert_eq!(rows.len(), 34);
    for (i, (la, a)) in rows.iter().enumerate() {
        for (j, (lb, b)) in rows.iter().enumerate() {
            assert_eq!(dataset_sort_cmp(a, b), i.cmp(&j), "{la} vs {lb}");
        }
    }
}

/// Reversed and strided permutations sort back to the fixture order, with
/// no panic from `sort_by`.
#[test]
fn dataset_sort_order_permutations_sort_to_the_fixture() {
    let rows = fixture();
    let labels: Vec<&String> = rows.iter().map(|(l, _)| l).collect();
    let reversed: Vec<_> = rows.iter().rev().cloned().collect();
    let strided: Vec<_> = (0..rows.len()).map(|i| rows[(i * 7) % rows.len()].clone()).collect();
    for mut input in [reversed, strided] {
        input.sort_by(|a, b| dataset_sort_cmp(&a.1, &b.1));
        let got: Vec<&String> = input.iter().map(|(l, _)| l).collect();
        assert_eq!(got, labels);
    }
}

#[test]
fn dataset_sort_order_type_rank_follows_declaration_order() {
    let hlc = HLC { physical_time: 1, logical_count: 0, node_id: 0 };
    let ascending = vec![
        TypedValue::Null,
        TypedValue::Bool(false),
        TypedValue::Bool(true),
        TypedValue::Float(f64::NEG_INFINITY),
        TypedValue::Int(0),
        TypedValue::Float(f64::NAN),
        TypedValue::Bitmap(i64::MIN),
        TypedValue::Bitmap(0),
        TypedValue::Text(String::new()),
        TypedValue::Blob(Vec::new()),
        TypedValue::Uuid(Uuid::nil()),
        TypedValue::Timestamp(0),
        TypedValue::Json(Vec::new()),
        TypedValue::Hlc(hlc),
        TypedValue::Fingerprint(Fingerprint256::new(0, 0, 0, 0)),
        TypedValue::Array(Vec::new()),
    ];
    for (i, a) in ascending.iter().enumerate() {
        for (j, b) in ascending.iter().enumerate() {
            assert_eq!(dataset_sort_cmp(a, b), i.cmp(&j), "{i} vs {j}");
        }
    }
}

#[test]
fn dataset_sort_order_arrays_compare_elementwise_then_by_length() {
    use TypedValue::*;
    assert_eq!(dataset_sort_cmp(&Array(vec![Int(1)]), &Array(vec![Int(1), Int(0)])), Ordering::Less);
    assert_eq!(dataset_sort_cmp(&Array(vec![Int(2)]), &Array(vec![Int(1), Int(9)])), Ordering::Greater);
    assert_eq!(dataset_sort_cmp(&Array(vec![Text("a".into())]), &Array(vec![Int(9)])), Ordering::Greater);
    assert_eq!(dataset_sort_cmp(&Array(vec![Float(f64::NAN)]), &Array(vec![Float(f64::INFINITY)])), Ordering::Greater);
    assert_eq!(dataset_sort_cmp(&Array(vec![Int(1)]), &Array(vec![Float(1.0)])), Ordering::Less);
}

/// The predicates keep their own order, unlike the sort: a NaN side and a
/// Text against an Int are false both ways, and an Int against a Float
/// compares numerically.
#[test]
fn dataset_predicates_keep_sql_comparison_semantics() {
    use TypedValue::*;
    assert!(!dataset_predicate_less(&Float(f64::NAN), &Float(1.0)));
    assert!(!dataset_predicate_less(&Float(1.0), &Float(f64::NAN)));
    assert!(!dataset_predicate_less(&Text("a".into()), &Int(1)));
    assert!(!dataset_predicate_less(&Int(1), &Text("a".into())));
    assert!(dataset_predicate_less(&Int(1), &Float(1.5)));
}

/// Ascending in the dataset sort order.
fn ascending() -> Vec<TypedValue> {
    use TypedValue::*;
    vec![
        Null,
        Float(f64::NEG_INFINITY),
        Int(-1),
        Float(-0.0),
        Float(0.5),
        Int(1),
        Float(1.0),
        Int(9_007_199_254_740_993),
        Float(f64::INFINITY),
        Float(f64::NAN),
        Text("10".into()),
        Text("9".into()),
    ]
}

fn loaded() -> (InMemoryDatasetStore, Uuid) {
    let ds = InMemoryDatasetStore::new();
    let id = Uuid::new_v4();
    let schema = DatasetSchema {
        columns: vec![
            ColumnDeclaration::new("k", ColumnType::Float),
            ColumnDeclaration::new("pos", ColumnType::Int),
        ],
        primary_key_column: Some("k".into()),
    };
    ds.create_dataset(id, &schema, &[]).unwrap();
    let rows: Vec<BTreeMap<String, TypedValue>> = ascending()
        .into_iter()
        .enumerate()
        .rev()
        .map(|(pos, k)| BTreeMap::from([("k".to_string(), k), ("pos".to_string(), TypedValue::Int(pos as i64))]))
        .collect();
    ds.append_rows(id, &rows).unwrap();
    (ds, id)
}

fn positions(rows: &[StorageRow]) -> Vec<i64> {
    rows.iter()
        .filter_map(|r| match r.get("pos") {
            Some(TypedValue::Int(p)) => Some(*p),
            _ => None,
        })
        .collect()
}

/// An empty dataset projection returns every column, as `None` does.
#[test]
fn empty_projection_returns_every_column_inmemory() {
    let (ds, id) = loaded();
    let projections: [Option<&[String]>; 2] = [None, Some(&[])];
    for columns in projections {
        let rows = ds.query_rows(id, None, &[], None, None, columns).unwrap();
        assert_eq!(rows.len(), ascending().len());
        assert_eq!(positions(&rows), (0..ascending().len() as i64).collect::<Vec<_>>());
        for row in &rows {
            assert_eq!(
                row.values.keys().map(String::as_str).collect::<Vec<_>>(),
                vec!["k", "pos"],
                "None and an empty projection return every dataset column"
            );
        }
    }
}

/// The PK pre-sort, `query_rows` ORDER BY (both directions, pagination,
/// a projection without the ORDER BY column) and `column_stats` min/max
/// follow the dataset sort order.
#[test]
fn inmemory_dataset_orders_by_the_dataset_sort_order() {
    let (ds, id) = loaded();
    let n = ascending().len() as i64;
    // Pre-sort: rows land in key order, and an unordered query returns
    // insertion order.
    let unordered = ds.query_rows(id, None, &[], None, None, None).unwrap();
    assert_eq!(positions(&unordered), (0..n).collect::<Vec<_>>());
    let k = Column::new("", "k");
    let up = ds
        .query_rows(id, None, &[OrderClause::new(k.clone(), OrderDirection::Ascending)], None, None, None)
        .unwrap();
    assert_eq!(positions(&up), (0..n).collect::<Vec<_>>());
    let down = ds
        .query_rows(id, None, &[OrderClause::new(k.clone(), OrderDirection::Descending)], None, None, None)
        .unwrap();
    assert_eq!(positions(&down), (0..n).rev().collect::<Vec<_>>());
    let cols = vec!["pos".to_string()];
    let page = ds
        .query_rows(id, None, &[OrderClause::new(k, OrderDirection::Ascending)], Some(3), Some(7), Some(&cols))
        .unwrap();
    assert_eq!(positions(&page), vec![7, 8, 9]);
    assert!(page.iter().all(|r| r.get("k").is_none()));
    let stats = ds.column_stats(id, "k").unwrap();
    assert_eq!(stats.min, TypedValue::Float(f64::NEG_INFINITY));
    assert_eq!(stats.max, TypedValue::Text("9".into()));
    assert_eq!(stats.null_count, 1);
}
