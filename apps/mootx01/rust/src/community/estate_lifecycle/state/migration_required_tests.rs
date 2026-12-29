// codechi:test zut
use crate::community::estate_lifecycle::state::migration_required;
use genius_locus_kit::estate_format::EstateFormatVersion;
use serde_json::{json, Value};

#[test]
fn migration_required_reports_the_upgrade_plan() {
    let target = EstateFormatVersion::CURRENT.to_string();
    for (found, source) in [(None, "none"), (Some(EstateFormatVersion { major: 1, minor: 18 }), "1.18")] {
        assert_eq!(
            Value::Object(migration_required("plan", "estate", "Home", found)),
            json!({"state":"migrationRequired","plan":{
                "id":"plan","estate":{"id":"estate","name":"Home","schemaVersion":source},
                "sourceVersion":source,"targetVersion":target,
                "expectedEffect":"Run mootx01 upgrade with the estate stopped; it brings the estate to this build's format."
            }}),
            "found {found:?}"
        );
    }
}
