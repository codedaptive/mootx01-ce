// codechi:test zut
use genius_locus_kit::EstatePreferenceValue;

use super::fact_extraction_startup_report::FactExtractionStartupReport;

#[test]
fn from_master_read_rows() {
    let rows: [(Result<EstatePreferenceValue, String>, bool, Option<&str>); 3] = [
        (Ok(EstatePreferenceValue::On), true, None),
        (Ok(EstatePreferenceValue::Off), false, Some("AriaResident: fact extraction off")),
        (
            Err("disk I/O".to_string()),
            false,
            Some("AriaResident: fact extraction master read failed (disk I/O); fact extraction off"),
        ),
    ];
    for (read, master_on, line) in rows {
        let label = format!("{read:?}");
        let report = FactExtractionStartupReport::from_master_read(read);
        assert_eq!(report.master_on, master_on, "{label}");
        assert_eq!(report.line.as_deref(), line, "{label}");
    }
}

#[test]
fn standing_field_rows() {
    let rows = [
        (true, true, "factExtraction=on extractor=built"),
        (true, false, "factExtraction=on extractor=none"),
        (false, true, "factExtraction=off extractor=built"),
        (false, false, "factExtraction=off extractor=none"),
    ];
    for (master_on, extractor_built, expected) in rows {
        let report = FactExtractionStartupReport { master_on, line: None };
        assert_eq!(report.standing_field(extractor_built), expected, "{master_on} {extractor_built}");
    }
}
