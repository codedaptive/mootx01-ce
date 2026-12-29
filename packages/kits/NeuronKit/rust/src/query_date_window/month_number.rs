// query_date_window/month_number.rs
//
// The `month_number` function.

pub(super) fn month_number(name: &str) -> Option<u32> {
    match name {
        "january" => Some(1), "february" => Some(2), "march" => Some(3),
        "april" => Some(4), "may" => Some(5), "june" => Some(6),
        "july" => Some(7), "august" => Some(8), "september" => Some(9),
        "october" => Some(10), "november" => Some(11), "december" => Some(12),
        _ => None,
    }
}
