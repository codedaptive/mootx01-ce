use super::fact_extraction_key::FACT_EXTRACTION_KEY;

pub(super) fn switch_line(enabled: bool) -> String {
    format!("{FACT_EXTRACTION_KEY} {}\n", if enabled { "on" } else { "off" })
}
