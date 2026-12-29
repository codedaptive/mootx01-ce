// codechi:test zit
use super::support::{config, json};
use fact_extraction_kit::{FactExtractionError, FactRouterConfig, FactRouterGroup, FactRouterThresholdMode, FactSettingSource};
use serde_json::Value;
use std::collections::BTreeMap;

#[test]
fn the_default_mode_is_bins() {
    assert_eq!(config().mode, FactRouterThresholdMode::Bins);
    let mut root = json("kgf_router_config_v2.json");
    root.as_object_mut().unwrap().remove("threshold_mode");
    let parse = |root: &Value| FactRouterConfig::parse(&serde_json::to_vec(root).unwrap(), None);
    assert_eq!(parse(&root).unwrap().mode, FactRouterThresholdMode::Bins);
    root["threshold_mode"] = "curves".into();
    assert_eq!(parse(&root).unwrap().mode, FactRouterThresholdMode::Curves);
    root["threshold_mode"] = "learned".into();
    assert_eq!(parse(&root).unwrap_err(), FactExtractionError::InvalidRequest("invalid finder router".into()));
}

/// Swift: `theSettingOverridesThePackageMode`.
#[test]
fn the_setting_overrides_the_package_mode() {
    use FactRouterThresholdMode::{Bins, Curves};
    use FactSettingSource::{Default, Package, Setting};
    let mut root = json("kgf_router_config_v2.json");
    root.as_object_mut().unwrap().remove("threshold_mode");
    let parse = |root: &Value, setting| FactRouterConfig::parse(&serde_json::to_vec(root).unwrap(), setting).unwrap();
    let triple = |c: &FactRouterConfig| (c.mode, c.mode_source, c.package_mode);
    // Neither states one: bins, by default.
    let unstated = parse(&root, None);
    assert_eq!(triple(&unstated), (Bins, Default, Bins));
    // The package's own applies when there is no setting.
    root["threshold_mode"] = "curves".into();
    assert_eq!(triple(&parse(&root, None)), (Curves, Package, Curves));
    // The setting overrides the package in both directions, and over an unstated package.
    let to_bins = parse(&root, Some(Bins));
    assert_eq!(triple(&to_bins), (Bins, Setting, Curves));
    root["threshold_mode"] = "bins".into();
    let to_curves = parse(&root, Some(Curves));
    assert_eq!(triple(&to_curves), (Curves, Setting, Bins));
    root.as_object_mut().unwrap().remove("threshold_mode");
    assert_eq!(triple(&parse(&root, Some(Curves))), (Curves, Setting, Bins));
    // The routing groups are the package's whatever the mode.
    assert!(to_curves.groups == unstated.groups && to_bins.groups == unstated.groups);
    assert_eq!([Setting.name(), Package.name(), Default.name()], ["setting", "package", "default"]);
}

/// Swift: `curvesWithoutItsParametersIsRefused`.
#[test]
fn curves_without_its_parameters_is_refused() {
    let mut root = json("kgf_router_config_v2.json");
    root["groups"]["factoid"].as_object_mut().unwrap().remove("curves");
    let parse = |root: &Value, setting| FactRouterConfig::parse(&serde_json::to_vec(root).unwrap(), setting);
    let refusal = FactExtractionError::InvalidRequest("finder router curves mode needs groups.factoid.curves".into());
    // Selected by the setting, or by the package with no setting: refused, never routed as bins.
    assert_eq!(parse(&root, Some(FactRouterThresholdMode::Curves)).unwrap_err(), refusal);
    assert!(parse(&root, None).unwrap().groups["factoid"].curves.is_none());
    root["threshold_mode"] = "curves".into();
    assert_eq!(parse(&root, None).unwrap_err(), refusal);
    // The bins mode reads cut bytes only, so the same package loads in bins.
    let bins = parse(&root, Some(FactRouterThresholdMode::Bins)).unwrap();
    assert!(bins.mode == FactRouterThresholdMode::Bins && bins.groups["factoid"].curves.is_none()
        && bins.groups["fact"].curves.is_some());
    // Present but malformed is the malformed-config refusal, whatever the mode.
    root["groups"]["factoid"]["curves"] = serde_json::json!({"K": 330, "KF": 330});
    assert_eq!(parse(&root, Some(FactRouterThresholdMode::Bins)).unwrap_err(),
        FactExtractionError::InvalidRequest("invalid finder router".into()));
    // Both groups without curves: the first in name order is named.
    root["groups"]["fact"].as_object_mut().unwrap().remove("curves");
    root["groups"]["factoid"].as_object_mut().unwrap().remove("curves");
    assert_eq!(parse(&root, None).unwrap_err(),
        FactExtractionError::InvalidRequest("finder router curves mode needs groups.fact.curves".into()));
}

/// Swift: `aTemplateInTwoGroupsIsRefused`.
#[test]
fn a_template_in_two_groups_is_refused() {
    let mut root = json("kgf_router_config_v2.json");
    // The fact group also lists the factoid template `age`, valid as a group on its own.
    let fact = root["groups"]["fact"].as_object_mut().unwrap();
    let variants: Vec<String> = fact["variants"].as_array().unwrap().iter().map(|v| v["id"].as_str().unwrap().to_string()).collect();
    let mut templates: Vec<String> = fact["templates"].as_array().unwrap().iter().map(|t| t.as_str().unwrap().to_string()).collect();
    templates.push("age".into());
    templates.sort();
    fact["templates"] = serde_json::json!(templates);
    fact["trusted"]["age"] = serde_json::json!(variants[0]);
    for variant in &variants {
        fact["cut"][variant]["age"] = serde_json::json!({"p": 0.5, "byte": 128});
        fact["curves"]["L_table"][variant]["age"] = serde_json::json!((0..256).collect::<Vec<u32>>());
    }
    let trusted: BTreeMap<String, String> = templates.iter().map(|t| (t.clone(), variants[0].clone())).collect();
    let cut: BTreeMap<String, BTreeMap<String, u8>> =
        variants.iter().map(|v| (v.clone(), templates.iter().map(|t| (t.clone(), 128)).collect())).collect();
    assert!(FactRouterGroup::new(templates.clone(), variants.clone(), trusted, cut, None).is_ok());
    let bytes = serde_json::to_vec(&root).unwrap();
    for mode in FactRouterThresholdMode::ALL {
        assert_eq!(FactRouterConfig::parse(&bytes, Some(mode)).unwrap_err(), FactExtractionError::InvalidRequest("invalid finder router".into()));
    }
}
