use super::fact_extraction_key::FACT_EXTRACTION_KEY;

pub(super) fn parse_switch(value: &str) -> Result<bool, String> {
    match value {
        "on" => Ok(true),
        "off" => Ok(false),
        _ => Err(format!("invalid value '{value}' for '{FACT_EXTRACTION_KEY}'; allowed: on, off")),
    }
}
