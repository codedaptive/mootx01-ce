pub(crate) fn today_date_utc() -> String {
    chrono::Utc::now().format("%Y-%m-%d").to_string()
}
