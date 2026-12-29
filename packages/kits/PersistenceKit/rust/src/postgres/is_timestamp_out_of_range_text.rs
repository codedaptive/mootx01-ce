use super::*;

pub(super) fn is_timestamp_out_of_range_text(stored_text: &str) -> bool {
    let Some(detail) = stored_text.strip_prefix(READ_FAILED_PREFIX) else {
        return false;
    };
    let micros = match detail.split(' ').nth(1) {
        Some("infinity") => i64::MAX,
        Some("-infinity") => i64::MIN,
        Some(count) => match count.parse::<i64>() {
            Ok(micros) => micros,
            Err(_) => return false,
        },
        None => return false,
    };
    timestamp_millis_in_range(micros).is_none() && timestamp_out_of_range_text(micros) == detail
}
