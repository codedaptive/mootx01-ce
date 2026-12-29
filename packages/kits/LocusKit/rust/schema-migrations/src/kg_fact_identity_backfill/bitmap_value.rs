use super::*;

pub(super) fn bitmap_value(row: &StorageRow, name: &str) -> i64 {
    match row.get(name) {
        Some(TypedValue::Bitmap(i)) | Some(TypedValue::Int(i)) => *i,
        _ => 0,
    }
}
