// codechi:test zut
use super::*;

#[test]
fn drawer_optional_date_cell_decode() {
    let cases: [(&str, Option<TypedValue>, Option<i64>); 6] = [
        ("timestamp", Some(TypedValue::Timestamp(1_700_000_000_123)), Some(1_700_000_000_123)),
        ("iso text", Some(TypedValue::Text("2023-11-14T22:13:20.123Z".into())), Some(1_700_000_000_123)),
        ("empty text", Some(TypedValue::Text("".into())), None),
        ("non-ISO text", Some(TypedValue::Text("NOT-A-DATE".into())), None),
        ("null", Some(TypedValue::Null), None),
        ("absent", None, None),
    ];
    for column in ["tombstonedAt", "subject_at"] {
        for (name, cell, expected) in &cases {
            let mut row = StorageRow::from_pairs([
                ("id", TypedValue::Text("d1".into())),
                ("filedAt", TypedValue::Timestamp(1_700_000_000_123)),
                ("eventTime", TypedValue::Timestamp(1_700_000_000_123)),
            ]);
            if let Some(cell) = cell {
                row.values.insert(column.into(), cell.clone());
            }
            let drawer = drawer_from_row(&row).unwrap();
            let actual = if column == "tombstonedAt" { drawer.tombstoned_at } else { drawer.subject_at };
            assert_eq!(actual, *expected, "{column}: {name}");
        }
    }
}

#[test]
fn drawer_date_cell_decode() {
    let cases = [
        ("timestamp", Some(TypedValue::Timestamp(1_700_000_000_123)), Ok(1_700_000_000_123), Ok(1_700_000_000_123)),
        ("int ms", Some(TypedValue::Int(1_700_000_000_123)), Ok(1_700_000_000_123), Ok(1_700_000_000_123)),
        ("iso text", Some(TypedValue::Text("2023-11-14T22:13:20.123Z".into())), Ok(1_700_000_000_123), Ok(1_700_000_000_123)),
        ("empty text", Some(TypedValue::Text("".into())), Ok(0), Err("")),
        ("non-ISO text", Some(TypedValue::Text("NOT-A-DATE".into())), Err("NOT-A-DATE"), Err("NOT-A-DATE")),
        ("null", Some(TypedValue::Null), Ok(0), Err("")),
        ("absent", None, Ok(0), Err("")),
    ];
    for column in ["filedAt", "eventTime"] {
        for (name, cell, filed_at, event_time) in &cases {
            let other = if column == "filedAt" { "eventTime" } else { "filedAt" };
            let mut row = StorageRow::from_pairs([
                ("id", TypedValue::Text("d1".into())),
                (other, TypedValue::Timestamp(1_700_000_000_123)),
            ]);
            if let Some(cell) = cell {
                row.values.insert(column.into(), cell.clone());
            }
            let actual = drawer_from_row(&row).map(|drawer| {
                if column == "filedAt" { drawer.filed_at } else { drawer.event_time }
            });
            let expected = if column == "filedAt" { filed_at } else { event_time };
            let expected = expected.map_err(|text| LocusKitError::CorruptStoredValue {
                table: "drawers".into(),
                column: column.into(),
                stored_text: text.into(),
            });
            assert_eq!(actual, expected, "{column}: {name}");
        }
    }
}
