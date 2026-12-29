// codechi:test zit
//! The observer stream contract for the PostgreSQL backend, without a server.
//! Over 300 lines: one test module whose six tests share its private fixtures; splitting it adds a path segment.

use super::*;
use crate::{deterministic_row_key, BlobChange, BlobEvent};
use std::sync::mpsc::TryRecvError;

/// A PostgreSQL storage over a URL that is never dialled. Construction opens no connection.
fn unreachable_storage() -> PostgresStorage {
    let backend = BackendConfiguration::Postgresql {
        connection_string: "postgres://nobody@127.0.0.1:1/nonexistent".into(),
        pool_size: 1,
        connection_timeout_secs: 0.05,
        idle_timeout_secs: 30.0,
    };
    PostgresStorage::new(EstateConfiguration::new(Uuid::new_v4(), backend))
        .expect("construct PostgreSQL storage without dialling")
}

fn all_events() -> BTreeSet<StorageEvent> {
    BTreeSet::from([StorageEvent::Insert, StorageEvent::Update, StorageEvent::Delete])
}

/// T1. A row subscription stays open after subscribing: nothing pending is
/// `Empty`, not `Disconnected`. Rust twin of the Swift NoOpObserver case.
#[test]
fn postgres_observe_stream_stays_open_after_subscribe() {
    let storage = unreachable_storage();
    let observer = storage.observer();
    let rx = observer.observe("items", all_events()).expect("observe items");
    let got = rx.try_recv();
    assert!(
        matches!(got, Err(TryRecvError::Empty)),
        "a fresh row subscription with nothing pending must be Empty (stream open), got {got:?}"
    );
}

/// T2. A blob subscription stays open after subscribing. The default
/// `observe_blobs` drops its sender, so today this is `Disconnected`.
#[test]
fn postgres_observe_blobs_stream_stays_open_after_subscribe() {
    let storage = unreachable_storage();
    let observer = storage.observer();
    let rx = observer.observe_blobs();
    let got = rx.try_recv();
    assert!(
        matches!(got, Err(TryRecvError::Empty)),
        "a fresh blob subscription with nothing pending must be Empty (stream open), got {got:?}"
    );
}

fn row_change(table: &str, key: RowKey, event: StorageEvent) -> TableChange {
    TableChange {
        table: table.to_string(),
        event,
        row_key: Some(key),
        values: None,
        hlc: None,
        origin: ChangeOrigin::Local,
        changed_columns: None,
    }
}

fn blob_put(key: &str) -> BlobChange {
    BlobChange {
        key: key.to_string(),
        event: BlobEvent::Put,
        bytes: Some(vec![1, 2, 3]),
    }
}

/// One label per pending change, in drain order. `TableChange` and `BlobChange`
/// have no `PartialEq`, so the assertions compare these labels.
fn labels(pending: &[PgPendingChange]) -> Vec<String> {
    pending
        .iter()
        .map(|p| match p {
            PgPendingChange::Row(c) => format!(
                "row {} {:?} {}",
                c.table,
                c.event,
                c.row_key.map(|k| k.to_string()).unwrap_or_else(|| "none".into())
            ),
            PgPendingChange::Blob(b) => format!("blob {:?} {}", b.event, b.key),
        })
        .collect()
}

/// T3. The per-transaction buffer drains in record order, then is empty; a
/// discard drops everything recorded before it.
#[test]
fn postgres_change_buffer_flushes_in_order_and_discard_drops_all() {
    let k1 = Uuid::new_v4();
    let k2 = Uuid::new_v4();
    let mut buffer = PgChangeBuffer::default();
    buffer.record_row(row_change("t1", k1, StorageEvent::Insert));
    buffer.record_blob(blob_put("h1"));
    buffer.record_row(row_change("t1", k2, StorageEvent::Update));

    let flushed = buffer.drain();
    assert_eq!(
        labels(&flushed),
        vec![
            format!("row t1 Insert {k1}"),
            "blob Put h1".to_string(),
            format!("row t1 Update {k2}"),
        ],
        "drain yields the three recorded changes in record order"
    );
    assert!(buffer.drain().is_empty(), "a second drain yields nothing");

    buffer.record_row(row_change("t1", k1, StorageEvent::Delete));
    buffer.record_blob(blob_put("h2"));
    buffer.discard();
    assert!(
        buffer.drain().is_empty(),
        "discard drops every change recorded before it"
    );
}

fn pk(columns: &[&str]) -> Vec<String> {
    columns.iter().map(|c| c.to_string()).collect()
}

const UUID_TEXT: &str = "6f1c2c1e-1b7a-4c1e-9d55-2f6f1d8e9a01";

/// T4. The key a PostgreSQL update or delete emits for one returned row, by
/// the primary-key rule that the SQLite delete uses. An integer keys by the
/// `integer_row_key` vectors only under a single key declared Int.
#[test]
fn postgres_returned_row_key_follows_primary_key_rule() {
    let u = Uuid::new_v4();
    let uuid_text = Uuid::parse_str(UUID_TEXT).expect("fixture UUID text");
    let int_vector = |text: &str| Some(Uuid::parse_str(text).expect("contract vector"));
    let vectors: Vec<(&str, Vec<String>, bool, TypedValue, Option<RowKey>)> = vec![
        ("pk [id], Uuid", pk(&["id"]), false, TypedValue::Uuid(u), Some(u)),
        ("pk [id], UUID text", pk(&["id"]), false, TypedValue::Text(UUID_TEXT.into()), Some(uuid_text)),
        (
            "pk [id], non-UUID text",
            pk(&["id"]),
            false,
            TypedValue::Text("abc".into()),
            Some(deterministic_row_key("abc")),
        ),
        ("pk [id], empty text", pk(&["id"]), false, TypedValue::Text(String::new()), None),
        ("pk [id] not Int, Integer 42", pk(&["id"]), false, TypedValue::Int(42), None),
        (
            "pk [id] Int, Integer 42",
            pk(&["id"]),
            true,
            TypedValue::Int(42),
            int_vector("052187c2-1ba7-5b50-95dd-f38323c2229a"),
        ),
        (
            "pk [id] Int, Integer -1",
            pk(&["id"]),
            true,
            TypedValue::Int(-1),
            int_vector("2506ca0c-6230-5fc6-bab0-735ca1f709a4"),
        ),
        ("pk [id] Int, Uuid", pk(&["id"]), true, TypedValue::Uuid(u), Some(u)),
        ("pk [a, b], UUID text", pk(&["a", "b"]), false, TypedValue::Text(UUID_TEXT.into()), Some(uuid_text)),
        ("pk [a, b], non-UUID text", pk(&["a", "b"]), false, TypedValue::Text("abc".into()), None),
        ("no pk (row_id), Uuid", pk(&[]), false, TypedValue::Uuid(u), Some(u)),
        ("no pk (row_id), Integer 7", pk(&[]), false, TypedValue::Int(7), None),
    ];
    for (label, primary_key, integer_key, value, expected) in vectors {
        assert_eq!(
            pg_returned_row_key(&value, &primary_key, integer_key),
            expected,
            "{label}: pg_returned_row_key({value:?}, {primary_key:?}, {integer_key})"
        );
    }
}

/// Server-free twin of Swift postgresInsertRowKeyFollowsRowIdRule: insert and
/// upsert resolve the first declared key column, or row_id with no declared key.
/// No-PK and single-PK fallbacks mint a fresh key; an integer in a single key
/// declared Int gives the `integer_row_key` shared vectors; a composite key
/// without a UUID first column gives the `composite_row_key` shared vectors.
#[test]
fn postgres_insert_row_key_follows_row_id_rule() {
    let text = "a1b2c3d4-e5f6-4789-8abc-def012345678";
    let key = Uuid::parse_str(text).expect("fixture UUID");
    let mut decoded_keys = Vec::new();
    for primary_key in [pk(&[]), pk(&["id"]), pk(&["a", "b"])] {
        let column = primary_key.first().map(String::as_str).unwrap_or("row_id");
        let schema = SchemaDeclaration::new(
            "insert-key-test", 1,
            vec![TableDeclaration::new("items", vec![], primary_key.clone())],
        );
        for value in [
            TypedValue::Uuid(key),
            TypedValue::Text(text.into()),
            TypedValue::Text(text.to_uppercase()),
        ] {
            // Decoys catch a resolver choosing row_id or a later composite column.
            let mut values = BTreeMap::from([
                ("row_id".to_string(), TypedValue::Uuid(Uuid::nil())),
                ("b".to_string(), TypedValue::Uuid(Uuid::nil())),
            ]);
            values.insert(column.into(), value);
            decoded_keys.push(extract_row_key(Some(&schema), "items", &values));
        }
        if primary_key.len() == 1 {
            let values = BTreeMap::from([(column.into(), TypedValue::Text("abc".into()))]);
            assert_eq!(extract_row_key(Some(&schema), "items", &values), deterministic_row_key("abc"));
        }
        let fallbacks = match primary_key.len() {
            0 => vec![
                Some(TypedValue::Int(7)), Some(TypedValue::Text(String::new())),
                Some(TypedValue::Text("x".into())), Some(TypedValue::Null), None,
            ],
            1 => vec![Some(TypedValue::Float(1.5))],
            _ => vec![],
        };
        for value in fallbacks {
            let values = value.map(|v| BTreeMap::from([(column.into(), v)])).unwrap_or_default();
            let first = extract_row_key(Some(&schema), "items", &values);
            let second = extract_row_key(Some(&schema), "items", &values);
            assert_ne!(first, Uuid::nil(), "a minted key is non-nil");
            assert_ne!(second, Uuid::nil(), "a minted key is non-nil");
            assert_ne!(first, second, "{primary_key:?}, {values:?}: two minted keys differ");
        }
    }
    assert_eq!(decoded_keys, vec![key; 9], "no-PK, single-PK and composite-PK UUID forms use the value");
    // The declared type of a single key is the gate: only Int keys an
    // integer; other declared types (Bitmap is INT8 on the server too) and
    // an undeclared column mint.
    for (column, value, expected) in [
        (ColumnDeclaration::int("id"), TypedValue::Int(1), Some("24645161-17d4-5be8-bc7b-3721c9a75bc5")),
        (ColumnDeclaration::int("id"), TypedValue::Int(42), Some("052187c2-1ba7-5b50-95dd-f38323c2229a")),
        (ColumnDeclaration::int("id"), TypedValue::Int(i64::MAX), Some("689af5fc-c45f-595b-965c-ae839ec6010d")),
        (ColumnDeclaration::bool_col("id"), TypedValue::Bool(true), None),
        (ColumnDeclaration::float("id"), TypedValue::Float(1.5), None),
        (ColumnDeclaration::bitmap("id"), TypedValue::Bitmap(7), None),
        (ColumnDeclaration::bitmap("id"), TypedValue::Int(7), None),
        (ColumnDeclaration::int("other"), TypedValue::Int(7), None),
    ] {
        let label = format!("{:?} key, {value:?}", column.column_type);
        let schema = SchemaDeclaration::new(
            "insert-key-test", 1,
            vec![TableDeclaration::new("items", vec![column], vec!["id".to_string()])],
        );
        let values = BTreeMap::from([("id".to_string(), value)]);
        let first = extract_row_key(Some(&schema), "items", &values);
        match expected {
            Some(vector) => assert_eq!(first.to_string(), vector, "{label}"),
            None => assert_ne!(first, extract_row_key(Some(&schema), "items", &values), "{label}: mints"),
        }
    }
    let schema = SchemaDeclaration::new(
        "insert-key-test", 1,
        vec![TableDeclaration::new("items", vec![], vec!["a".to_string(), "b".to_string()])],
    );
    let txt = |s: &str| TypedValue::Text(s.into());
    for (values, expected) in [
        (vec![("a", txt("a:b")), ("b", txt("c"))], "f034aecf-4a88-53b0-ab87-312a99011d76"),
        (vec![("a", txt("a")), ("b", txt("b:c"))], "7d3c3c19-8765-56ba-a329-ae829c64183d"),
        (vec![("a", TypedValue::Int(1)), ("b", txt("x"))], "85a52f05-7496-5151-9298-78a7e5fa6bdc"),
        (vec![("a", txt("1")), ("b", txt("x"))], "9fae755d-a925-57f5-a327-5aed0853fd63"),
        (vec![("a", txt("x"))], "f472e2de-1167-5070-aee9-e2200579ab2c"),
        (vec![("a", txt("x")), ("b", TypedValue::Null)], "f472e2de-1167-5070-aee9-e2200579ab2c"),
    ] {
        let values: BTreeMap<String, TypedValue> =
            values.into_iter().map(|(column, value)| (column.to_string(), value)).collect();
        assert_eq!(
            extract_row_key(Some(&schema), "items", &values).to_string(),
            expected,
            "{values:?}: composite key"
        );
    }
}

/// T5. The key a PostgreSQL dataset append emits for one row, read from its
/// `row_id` column. The random fallback for a non-UUID or missing `row_id` is
/// checked only for presence (non-nil); its value is not pinned.
#[test]
fn postgres_dataset_row_key_follows_row_id_rule() {
    use crate::row_key_derivation::dataset_row_key;

    let u = Uuid::new_v4();
    let with_row_id = |value: TypedValue| BTreeMap::from([("row_id".to_string(), value)]);

    assert_eq!(
        dataset_row_key(&with_row_id(TypedValue::Uuid(u))),
        u,
        "row_id Uuid is the key"
    );
    assert_eq!(
        dataset_row_key(&with_row_id(TypedValue::Text(UUID_TEXT.into()))),
        Uuid::parse_str(UUID_TEXT).expect("fixture UUID text"),
        "row_id UUID text is the key"
    );
    assert_ne!(
        dataset_row_key(&with_row_id(TypedValue::Text("x".into()))),
        Uuid::nil(),
        "row_id text that is not a UUID still yields a key"
    );
    assert_ne!(
        dataset_row_key(&BTreeMap::new()),
        Uuid::nil(),
        "a row with no row_id still yields a key"
    );
}
