// codechi:test zit
// Levels: a quality level row per fact kind, and the known kinds are the
// router config's templates.

use std::collections::BTreeMap;

use genius_locus_kit::estate_preference_table::{
    EstatePreferenceRow, FactQualityLevelError, FactQualityLevelSetting,
};

use super::support::{memory_table, NOW};

/// Swift: `qualityLevelRows`.
#[test]
fn a_quality_level_row_per_kind_is_set_read_back_and_refused() {
    let (table, _) = memory_table();
    assert!(table.quality_level_rows().unwrap().is_empty());
    table.set_quality_level("age", "95", NOW).unwrap();
    table.set_quality_level("event", "75", NOW).unwrap();
    table.set_quality_level("age", "80", NOW).unwrap();
    let rows = BTreeMap::from([("age".to_string(), "80".to_string()), ("event".to_string(), "75".to_string())]);
    assert_eq!(table.quality_level_rows().unwrap(), rows);
    assert_eq!(table.set_quality_level("not_a_kind", "90", NOW), Err(FactQualityLevelError::UnknownKind("not_a_kind".into())));
    for bad in ["70", "090", "90.0", "", "high"] {
        assert_eq!(
            table.set_quality_level("age", bad, NOW),
            Err(FactQualityLevelError::InvalidLevel { kind: "age".into(), value: bad.into() })
        );
    }
    assert_eq!(
        FactQualityLevelError::InvalidLevel { kind: "age".into(), value: "70".into() }.to_string(),
        "invalid level '70' for fact kind 'age'; allowed: 95, 90, 85, 80, 75"
    );
    assert_eq!(table.quality_level_rows().unwrap(), rows);
    // The level rows are not closed rows, and a closed row is not a level row.
    table.set(EstatePreferenceRow::FactThresholdMode, "bins", NOW).unwrap();
    assert_eq!(table.values().unwrap(), BTreeMap::from([(EstatePreferenceRow::FactThresholdMode, "bins".to_string())]));
    assert_eq!(table.quality_level_rows().unwrap().len(), 2);
}

/// Swift: `qualityLevelKindsAreTheRouterTemplates`.
#[test]
fn the_known_fact_kinds_are_the_router_templates() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../FactExtractionKit/Tests/Conformance/kgf_router_config_v2.json");
    let config: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut templates: Vec<String> = config["groups"]
        .as_object()
        .unwrap()
        .values()
        .flat_map(|g| g["templates"].as_array().unwrap().iter().map(|t| t.as_str().unwrap().to_string()))
        .collect();
    templates.sort();
    assert_eq!(FactQualityLevelSetting::KINDS.to_vec(), templates);
    assert_eq!((FactQualityLevelSetting::LEVELS, FactQualityLevelSetting::DEFAULT_LEVEL), ([95, 90, 85, 80, 75], 90));
}
