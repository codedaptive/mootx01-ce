// codechi:test zit
use mootx01_cli::test_support::{ScratchDir, CONFIGURATION_TEST_LOCK};

use super::support::{expected_line, pre_catalog_steps_in, Files};

#[test]
fn pre_catalog_estate_steps_return_the_typed_failure_text() {
    let _lock = CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let rows: [(&str, Files, Result<(), &str>); 2] = [
        ("nothing pending", &[], Ok(())),
        ("lone flat estate", &[("estate.sqlite", Some(b"flat"))], Ok(())),
    ];
    for (row, before, expected) in rows {
        let root = ScratchDir::new("pre-catalog-steps");
        let result = pre_catalog_steps_in(&root, before);
        assert_eq!(result, Some(expected.map_err(|text| expected_line(&root, text))), "{row}");
    }
}
