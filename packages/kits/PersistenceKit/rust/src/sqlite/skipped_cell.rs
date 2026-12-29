use super::ColumnType;
use crate::timestamp::is_out_of_range_year_text;

pub(super) fn skipped_cell(kit: Option<ColumnType>, stored_text: &str) -> (&'static str, Option<&str>) {
    match kit {
        Some(ColumnType::Uuid) => ("uuid does not parse", None),
        Some(ColumnType::Timestamp) if is_out_of_range_year_text(stored_text) => {
            ("timestamp is outside 0001-9999", Some(stored_text))
        }
        Some(ColumnType::Timestamp) => ("timestamp does not parse", None),
        _ => ("value does not decode", None),
    }
}
