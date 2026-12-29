use super::*;

pub(super) fn tombstone(table: &str, row_key: Uuid) -> TableChange {
    TableChange {
        table: table.to_string(),
        event: StorageEvent::Delete,
        row_key: Some(row_key),
        values: None,
        origin: ChangeOrigin::Local,
        hlc: None,
        changed_columns: None,
    }
}
