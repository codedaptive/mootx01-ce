// codechi:test zit
//! The finder level map (a quality level per kind) against the shared
//! vector `Tests/Conformance/kgf_level_map_v1.json` and the placeholder
//! `kgf_level_map_placeholder.json` (both written by `kgf_level_map_v1.py`).
//! Mirror of Swift `FactLevelMapConformanceTests`; both ports read the same files.
use fact_extraction_kit::{
    level_map_refusal, record_bytes, route_bin, route_record, FactLevelMap, FactLevelResolution, FactLevelRule, FactRouterConfig,
    FactRouterOutput, FactRouterThresholdMode,
};
use serde_json::Value;
use std::collections::BTreeMap;

fn conformance(name: &str) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../Tests/Conformance").join(name)).unwrap()
}

fn json(name: &str) -> Value {
    serde_json::from_slice(&conformance(name)).unwrap()
}

fn config() -> FactRouterConfig {
    FactRouterConfig::parse(&conformance("kgf_router_config_v2.json"), None).unwrap()
}

fn vector() -> Value {
    json("kgf_level_map_v1.json")
}

fn map_text(v: &Value) -> Vec<u8> {
    v["map_text"].as_str().unwrap().as_bytes().to_vec()
}

fn rule(raw: &Value) -> FactLevelRule {
    let byte = |v: &Value| v.as_u64().unwrap() as u8;
    FactLevelRule {
        strong: raw["strong"].as_str().unwrap().into(),
        t_a: byte(&raw["tA"]),
        b_a: byte(&raw["bA"]),
        t_b: raw["tB"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), byte(v))).collect(),
    }
}

fn levels(raw: &Value) -> BTreeMap<String, u8> {
    raw.as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_u64().unwrap() as u8)).collect()
}

#[test]
fn the_map_parses() {
    let v = vector();
    let map = FactLevelMap::parse(&map_text(&v)).unwrap();
    let expected = v["map"].as_object().unwrap();
    assert_eq!(map.kinds.keys().collect::<Vec<_>>(), expected.keys().collect::<Vec<_>>());
    for (kind, by_level) in expected {
        let by_level = by_level.as_object().unwrap();
        assert_eq!(map.kinds[kind].len(), by_level.len(), "{kind} levels");
        for (level, raw) in by_level {
            assert_eq!(map.kinds[kind][&level.parse::<u8>().unwrap()], rule(raw), "{kind} {level}");
        }
    }
    map.validate(&config()).unwrap();
}

#[test]
fn malformed_maps_are_refused() {
    let v = vector();
    for row in v["malformed"].as_array().unwrap() {
        assert_eq!(FactLevelMap::parse(row["text"].as_str().unwrap().as_bytes()), Err(level_map_refusal()), "{}", row["why"]);
    }
    // A byte-order mark before a valid map.
    let mut bom = vec![0xEF, 0xBB, 0xBF];
    bom.extend(map_text(&v));
    assert_eq!(FactLevelMap::parse(&bom), Err(level_map_refusal()));
    let config = config();
    let rows = v["against_router"].as_array().unwrap();
    assert!(rows.iter().any(|r| r["why"].as_str().unwrap().contains("Jev")));
    for row in rows {
        let map = FactLevelMap::parse(row["text"].as_str().unwrap().as_bytes()).unwrap();
        assert_eq!(map.validate(&config), Err(level_map_refusal()), "{}", row["why"]);
    }
}

#[test]
fn fallback_picks_the_next_looser_level() {
    let v = vector();
    let map = FactLevelMap::parse(&map_text(&v)).unwrap();
    let config = config();
    for row in v["resolutions"].as_array().unwrap() {
        let asked = levels(&row["levels"]);
        let resolution = map.resolve(&asked, &config);
        assert_eq!(resolution.kinds.len(), 39);
        for (kind, applied) in row["applied"].as_object().unwrap() {
            let got = resolution.kinds.iter().find(|k| &k.kind == kind).unwrap().applied;
            assert_eq!(got, applied.as_u64().map(|l| l as u8), "{asked:?} {kind}");
        }
        assert_eq!(resolution.fallback_text(), row["fallback_text"].as_str().unwrap(), "{asked:?}");
    }
}

#[test]
fn the_rule_at_its_edges() {
    let v = vector();
    let config = config();
    for row in v["edges"].as_array().unwrap() {
        let kind = row["kind"].as_str().unwrap();
        let r = rule(&row["rule"]);
        let group = config.groups[row["group"].as_str().unwrap()].applying(BTreeMap::from([(kind.to_string(), r.clone())])).unwrap();
        assert_eq!(group.trusted[kind], r.strong);
        let given = row["bytes"].as_object().unwrap();
        let bytes: BTreeMap<String, u8> =
            group.variants.iter().map(|v| (v.clone(), given.get(v).map_or(0, |b| b.as_u64().unwrap() as u8))).collect();
        let expected = row["expected"].as_array().map(|e| (e[0].as_u64().unwrap() as u8, e[1].as_i64().unwrap()));
        assert_eq!(route_bin(kind, &bytes, &group, FactRouterThresholdMode::Bins), expected, "{}", row["name"]);
    }
    // The strong variant's best span is the span read for the kind.
    let strong = FactLevelRule { strong: "factoid_arctic_soft".into(), t_a: 1, b_a: 0, t_b: BTreeMap::from([("factoid_gliclass_soft".into(), 1)]) };
    let group = config.groups["factoid"].applying(BTreeMap::from([("age".to_string(), strong.clone())])).unwrap();
    let probabilities = BTreeMap::from([
        ("factoid_gliclass_soft".to_string(), vec![BTreeMap::from([("age".to_string(), 0.9)]), BTreeMap::from([("age".to_string(), 0.1)])]),
        ("factoid_arctic_soft".to_string(), vec![BTreeMap::from([("age".to_string(), 0.2)]), BTreeMap::from([("age".to_string(), 0.6)])]),
    ]);
    let record = record_bytes(&probabilities, &group);
    assert_eq!((record.trusted_spans["age"], record.trusted_probabilities["age"]), (1, 0.6));
    let with = |f: &dyn Fn(&mut FactLevelRule)| {
        let mut r = strong.clone();
        f(&mut r);
        r
    };
    // A rule with no weak variant is "A alone" when b_a equals t_a; the strong variant is then the trusted one.
    let alone = with(&|r| {
        r.t_a = 7;
        r.b_a = 7;
        r.t_b.clear();
    });
    let group = config.groups["factoid"].applying(BTreeMap::from([("age".to_string(), alone)])).unwrap();
    assert!(group.trusted["age"] == "factoid_arctic_soft" && group.level_rules["age"].t_b.is_empty());
    // A rule the group cannot hold is refused, an empty t_b with a backup band (b_a below t_a) included.
    for bad in [
        with(&|r| r.strong = "fact_arctic_soft".into()),
        with(&|r| r.b_a = 2),
        with(&|r| r.t_b.clear()),
        with(&|r| { r.t_b = BTreeMap::from([("factoid_arctic_soft".into(), 1)]); }),
    ] {
        assert_eq!(config.groups["factoid"].applying(BTreeMap::from([("age".to_string(), bad)])), Err(level_map_refusal()));
    }
    assert_eq!(config.groups["factoid"].applying(BTreeMap::from([("event".to_string(), strong)])), Err(level_map_refusal()));
}

fn check(output: &FactRouterOutput, expected: &Value, label: &str) {
    let got: BTreeMap<String, Option<u64>> = output.bins.iter().map(|(t, b)| (t.clone(), b.map(u64::from))).collect();
    let want: BTreeMap<String, Option<u64>> = expected["bins"].as_object().unwrap().iter().map(|(t, b)| (t.clone(), b.as_u64())).collect();
    assert_eq!(got, want, "{label} bins");
    let detail: Vec<(String, u64, i64)> = expected["send_detail"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| (d["template"].as_str().unwrap().into(), d["bin"].as_u64().unwrap(), d["sort"].as_i64().unwrap()))
        .collect();
    let got_detail: Vec<(String, u64, i64)> = output.send.iter().map(|r| (r.template.clone(), r.bin as u64, r.sort)).collect();
    assert_eq!(got_detail, detail, "{label} send");
    let want_bitmaps = [1, 2, 3].map(|b| expected["bitmaps"][format!("bin{b}")].as_i64().unwrap());
    assert_eq!(output.bitmaps, want_bitmaps, "{label} bitmaps");
}

#[test]
fn the_placeholder_reproduces_the_bins_cut() {
    let config = config();
    let map = FactLevelMap::parse(&conformance("kgf_level_map_placeholder.json")).unwrap();
    map.validate(&config).unwrap();
    let strict: BTreeMap<String, u8> = config.groups.values().flat_map(|g| g.templates.iter().map(|t| (t.clone(), 95))).collect();
    let parity = json("kgf_router_parity_v2.json");
    for asked in [BTreeMap::new(), strict] {
        let resolution = map.resolve(&asked, &config);
        assert!(resolution.kinds.iter().all(|k| k.applied == Some(90)));
        let mut checked = 0;
        for (name, group) in parity["groups"].as_object().unwrap() {
            let routed = config.groups[name].applying(resolution.rules.get(name).cloned().unwrap_or_default()).unwrap();
            assert_eq!(routed.level_rules.len(), routed.templates.len());
            for row in group["records"].as_array().unwrap() {
                let bytes: BTreeMap<String, BTreeMap<String, u8>> = row["scores"]
                    .as_object()
                    .unwrap()
                    .iter()
                    .map(|(v, by_t)| {
                        (v.clone(), by_t.as_object().unwrap().iter().map(|(t, s)| (t.clone(), s["byte"].as_u64().unwrap() as u8)).collect())
                    })
                    .collect();
                let output = route_record(&bytes, &BTreeMap::new(), &routed, FactRouterThresholdMode::Bins, config.ceiling);
                check(&output, &row["expected"]["bins"], &format!("{} placeholder", row["record"]));
                checked += 1;
            }
        }
        assert_eq!(checked, 110);
    }
}

#[test]
fn the_applied_difference() {
    let v = vector();
    let map = FactLevelMap::parse(&map_text(&v)).unwrap();
    let config = config();
    let base = map.resolve(&BTreeMap::new(), &config);
    let at = |pairs: &[(&str, u8)]| map.resolve(&pairs.iter().map(|(k, l)| (k.to_string(), *l)).collect(), &config);
    assert_eq!(base.applied_difference(&base), "");
    assert_eq!(at(&[("age", 95)]).applied_difference(&base), "");
    assert_eq!(at(&[("age", 80), ("event", 95)]).applied_difference(&base), "age=80,event=95");
    assert_eq!(at(&[("age", 75)]).applied_difference(&base), "age=bins");
    let unmapped = FactLevelResolution::unmapped(&BTreeMap::from([("age".to_string(), 80)]), &config);
    // No map: every mapped kind (age, and residence's A-alone rule) moves to its bins cut.
    assert_eq!(unmapped.applied_difference(&base), "age=bins,residence=bins");
    // Two levels with equal rules are no difference: moving between them re-extracts nothing.
    let equal = FactLevelMap::parse(br#"{"schema_version":1,"kinds":{"age":{"90":{"strong":"factoid_arctic_soft","tA":150,"bA":100,"tB":{"factoid_gliclass_soft":120}},"80":{"strong":"factoid_arctic_soft","tA":150,"bA":100,"tB":{"factoid_gliclass_soft":120}}}}}"#).unwrap();
    let at_80 = equal.resolve(&BTreeMap::from([("age".to_string(), 80)]), &config);
    assert_eq!(at_80.applied_difference(&equal.resolve(&BTreeMap::new(), &config)), "");
}
