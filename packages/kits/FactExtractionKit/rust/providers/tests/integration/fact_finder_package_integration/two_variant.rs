use fact_extraction_kit::{FactRoutedFinding, FactSelectorPass, FactTemplateFinding, FactTemplateSelector};
use fact_extraction_kit_providers::{FactFinderPackage, FactFinderSelector};
use serde_json::{json, Value};
use sha2::Digest;
use std::{collections::BTreeMap, sync::Arc};

use super::support::{package, package_vector, stub, Table};

/// Edits that turn the vector's package into a two-variant one, shaped as p2's
/// kgf-finders-winners-v1 export: the fact finder keeps only its GLiClass
/// variant, the factoid finder only its Arctic variant (trusted for both its
/// templates), so no template has an alternative. The router config drops the
/// other variant from `variants`, `cut` and `curves`, and the manifest re-pins
/// its SHA-256. Swift: `twoVariantEdits`.
fn two_variant_edits() -> Vec<Value> {
    let mut router: Value = serde_json::from_str(package_vector()["router"].as_str().unwrap()).unwrap();
    for (name, keep) in [("fact", "fact_gliclass_plain"), ("factoid", "factoid_arctic_plain")] {
        let group = &mut router["groups"][name];
        group["variants"].as_array_mut().unwrap().retain(|v| v["id"] == keep);
        group["cut"].as_object_mut().unwrap().retain(|k, _| k == keep);
        group["curves"]["L_table"].as_object_mut().unwrap().retain(|k, _| k == keep);
        for trusted in group["trusted"].as_object_mut().unwrap().values_mut() {
            *trusted = json!(keep);
        }
    }
    let text = serde_json::to_string(&router).unwrap();
    let pin: String = sha2::Sha256::digest(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
    vec![
        json!({"target": "router", "value": text}),
        json!({"target": "manifest", "path": ["router_config_sha256"], "value": pin}),
        json!({"target": "manifest", "path": ["finders", "fact", "variants"],
               "value": {"fact_gliclass_plain": ["fact_gliclass_plain_s42"]}}),
        json!({"target": "manifest", "path": ["finders", "factoid", "variants"],
               "value": {"factoid_arctic_plain": ["factoid_arctic_plain_s42"]}}),
        json!({"target": "member_dir:fact_arctic_plain_s42"}),
        json!({"target": "member_dir:factoid_gliclass_plain_s42"}),
        json!({"target": "member_dir:factoid_gliclass_plain_s43"}),
    ]
}

/// Swift: `aTwoVariantPackageRoutesWithoutAlternatives`.
#[test]
fn a_two_variant_package_loads_and_routes_every_candidate_in_one_bin_with_bins_1_and_3_empty() {
    let dir = package(&two_variant_edits(), "gliclass-onnx");
    let package = FactFinderPackage::load(dir.path(), None).unwrap();
    let variants: Vec<Vec<&str>> =
        package.finders.iter().map(|f| f.variants.iter().map(|v| v.id.as_str()).collect()).collect();
    assert_eq!(variants, [vec!["fact_gliclass_plain"], vec!["factoid_arctic_plain"]]);
    let seeds: Vec<&str> = package.members().iter().map(|m| m.seed.name.as_str()).collect();
    assert_eq!(seeds, ["fact_gliclass_plain_s42", "factoid_arctic_plain_s42"]);
    // fact: event, GLiClass 0.75 on span 0 (byte 159, cut 128) passes alone: bin 2; purchase scores 0.
    // factoid: age, Arctic 0.875 on span 0 passes alone: bin 2; birthday scores 0. With no alternative
    // anywhere, no candidate can reach bin 1 or bin 3.
    let (a, b) = ("x <<EOF age", "age two");
    let span = |pairs: &[(&'static str, f64)]| pairs.iter().copied().collect::<BTreeMap<_, _>>();
    let values: Table = BTreeMap::from([
        ("fact_gliclass_plain_s42", BTreeMap::from([("x < <EOF age", span(&[("event", 0.75), ("purchase", 0.0)])),
            (b, span(&[("event", 0.125), ("purchase", 0.0)]))])),
        ("factoid_arctic_plain_s42", BTreeMap::from([(a, span(&[("age", 0.875), ("birthday", 0.0)])),
            (b, span(&[("age", 0.25), ("birthday", 0.0)]))])),
    ]);
    let finders = FactFinderSelector::new(package, stub(values, Arc::default())).unwrap();
    assert_eq!(finders.find_passes(), 2);
    let spans = [a.to_string(), b.to_string()];
    let passes: Vec<FactSelectorPass> = (0..finders.find_passes()).map(|p| finders.find_pass(p, &spans).unwrap()).collect();
    let explained = finders.route_explained(&spans, &passes).unwrap();
    let entry = |span: usize, template: &str, confidence: f64| FactRoutedFinding {
        span,
        finding: FactTemplateFinding { template: template.into(), variant: None, confidence },
    };
    assert_eq!(explained.entries, [entry(0, "event", 0.75), entry(0, "age", 0.875)]);
    let finder_names: Vec<&str> = explained.groups.iter().map(|g| g.finder.as_str()).collect();
    assert_eq!(finder_names, ["fact", "factoid"]);
    assert_eq!(explained.groups[0].output.bins,
        BTreeMap::from([("event".to_string(), Some(2)), ("purchase".to_string(), None)]));
    assert_eq!(explained.groups[1].output.bins,
        BTreeMap::from([("age".to_string(), Some(2)), ("birthday".to_string(), None)]));
    for group in &explained.groups {
        let output = &group.output;
        // Bins 1 and 3 are empty; each sent template is in exactly one bin's bitmap.
        assert!(output.bitmaps[0] == 0 && output.bitmaps[2] == 0, "{}", group.finder);
        assert!(output.bins.values().flatten().all(|bin| *bin == 2), "{}", group.finder);
        assert!(output.send.iter().all(|s| s.bin == 2), "{}", group.finder);
        assert_eq!(output.bitmaps.iter().map(|b| b.count_ones() as usize).sum::<usize>(), output.send.len(), "{}", group.finder);
    }
}
