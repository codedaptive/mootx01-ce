use genius_locus_kit::EstatePreferenceValue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FactExtractionStartupReport {
    pub(crate) master_on: bool,
    pub(crate) line: Option<String>,
}

impl FactExtractionStartupReport {
    pub(crate) fn from_master_read(read: Result<EstatePreferenceValue, String>) -> Self {
        match read {
            Ok(EstatePreferenceValue::Off) => Self {
                master_on: false,
                line: Some("AriaResident: fact extraction off".to_string()),
            },
            Ok(_) => Self { master_on: true, line: None },
            Err(reason) => Self {
                master_on: false,
                line: Some(format!(
                    "AriaResident: fact extraction master read failed ({reason}); fact extraction off"
                )),
            },
        }
    }

    pub(crate) fn standing_field(&self, extractor_built: bool) -> String {
        let master = if self.master_on { "on" } else { "off" };
        let extractor = if extractor_built { "built" } else { "none" };
        format!("factExtraction={master} extractor={extractor}")
    }
}
