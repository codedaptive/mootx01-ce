use super::is_timestamp_out_of_range_text;

pub(super) fn skipped_cell(stored_text: &str) -> (&str, Option<&str>) {
    if is_timestamp_out_of_range_text(stored_text) {
        ("timestamp is outside 0001-9999", Some(stored_text))
    } else {
        (stored_text, None)
    }
}
