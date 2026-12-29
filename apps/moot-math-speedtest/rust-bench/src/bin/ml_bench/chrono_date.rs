pub(crate) fn chrono_date() -> String {
    chrono::Utc::now().format("%Y-%m-%d").to_string()
}
