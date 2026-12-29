// codechi:test rit
use crate::runtime::*;
use crate::test_scratch::ScratchDir;

#[cfg(feature = "arctic-selector")]
use super::support::split;

/// A build without the selector runtime refuses every selector package at activation, and status says so.
#[cfg(not(feature = "arctic-selector"))]
#[test]
fn fact_chain_status_without_the_selector_runtime_names_it() {
    let dir = ScratchDir::new("fact-status-nofeature");
    std::fs::create_dir_all(dir.join("selector")).unwrap();
    std::fs::write(dir.join("config.json"),
        serde_json::to_vec(&serde_json::json!({"fact_extraction": {"selector_package": dir.join("selector")}})).unwrap()).unwrap();
    assert_eq!(fact_chain_status_lines(dir.path(), &FactChainPreferences::default()), ["Fact threshold mode: unavailable (this build runs no selector package)",
        "Fact judge: unavailable (this build runs no selector package)",
        "Fact quality levels: unavailable (this build runs no selector package)"]);
}

/// Status reads the manifest, the router config and the level
/// map, never the members, so the shared conformance router and map stand in for a package.
#[cfg(feature = "arctic-selector")]
#[test]
fn fact_chain_status_reports_the_quality_levels() {
    use sha2::Digest;
    let dir = ScratchDir::new("fact-levels-status");
    let selector = dir.join("selector");
    std::fs::create_dir_all(&selector).unwrap();
    let conformance = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../FactExtractionKit/Tests/Conformance");
    let router = std::fs::read(conformance.join("kgf_router_config_v2.json")).unwrap();
    let vector: serde_json::Value = serde_json::from_slice(&std::fs::read(conformance.join("kgf_level_map_v1.json")).unwrap()).unwrap();
    let map = vector["map_text"].as_str().unwrap().as_bytes().to_vec();
    let sha = |bytes: &[u8]| format!("{:x}", sha2::Sha256::digest(bytes));
    std::fs::write(selector.join("router_config.json"), &router).unwrap();
    let place = |pinned: Option<String>, map_file: bool| {
        let mut manifest = serde_json::json!({"architecture": "kgf-finders-v2", "router_config_sha256": sha(&router)});
        if let Some(pin) = pinned { manifest["level_map_sha256"] = pin.into(); }
        std::fs::write(selector.join("selector_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
        if map_file { std::fs::write(selector.join("level-map.json"), &map).unwrap(); } else { let _ = std::fs::remove_file(selector.join("level-map.json")); }
    };
    std::fs::write(dir.join("config.json"), serde_json::to_vec(&serde_json::json!({"fact_extraction": {"selector_package": selector}})).unwrap()).unwrap();
    let lines = |levels: &[(&str, &str)], mode: Option<&str>| {
        let mut preferences = FactChainPreferences::default();
        preferences.levels = levels.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        if let Some(mode) = mode {
            preferences.rows.insert(genius_locus_kit::estate_preference_table::EstatePreferenceRow::FactThresholdMode, mode.into());
        }
        fact_chain_status_lines(dir.path(), &preferences)
    };
    place(None, false);
    assert_eq!(lines(&[("age", "80")], None)[2], "Fact quality levels: no level map (every kind keeps its bins cut)");
    place(Some(sha(&map)), true);
    let resolutions = vector["resolutions"].as_array().unwrap();
    assert_eq!(lines(&[], None)[2], format!("Fact quality levels: fallback {}", resolutions[0]["fallback_text"].as_str().unwrap()));
    assert_eq!(lines(&[("age", "85")], None)[2], format!("Fact quality levels: fallback {}", resolutions[2]["fallback_text"].as_str().unwrap()));
    assert_eq!(lines(&[("age", "80")], Some("curves"))[2], "Fact quality levels: not applied (curves mode)");
    let refused = "fact_extraction.level.age must be 95, 90, 85, 80 or 75";
    assert_eq!(lines(&[("age", "70")], None), [format!("Fact threshold mode: unavailable ({refused})"),
        format!("Fact judge: unavailable ({refused})"), format!("Fact quality levels: unavailable ({refused})")]);
    // A null pin is no pin, as the package load reads it: status agrees with activation.
    std::fs::write(selector.join("selector_manifest.json"), serde_json::to_vec(&serde_json::json!({"architecture": "kgf-finders-v2",
        "router_config_sha256": sha(&router), "level_map_sha256": null})).unwrap()).unwrap();
    let _ = std::fs::remove_file(selector.join("level-map.json"));
    assert_eq!(lines(&[], None)[2], "Fact quality levels: no level map (every kind keeps its bins cut)");
    // A level map the manifest does not pin is refused as the package load refuses it.
    place(None, true);
    assert_eq!(lines(&[], None)[2], "Fact quality levels: unavailable (invalid finder level map)");
}

/// Needs the selector runtime, which status reads
/// the selector's architecture through.
#[cfg(feature = "arctic-selector")]
#[test]
fn fact_chain_status_lines_name_each_switch_and_its_source() {
    use sha2::Digest;
    let dir = ScratchDir::new("fact-status");
    let (selector, judge) = (dir.join("selector"), dir.join("judge"));
    std::fs::create_dir_all(&selector).unwrap();
    std::fs::create_dir_all(&judge).unwrap();
    std::fs::write(judge.join("judge_manifest.json"), br#"{"schema_version":2}"#).unwrap();
    // The package paths go to config.json, the switches to the preferences rows.
    let preferences = std::cell::RefCell::new(FactChainPreferences::default());
    let write = |fact: serde_json::Value| {
        let (fact, rows) = split(fact);
        *preferences.borrow_mut() = rows;
        std::fs::write(dir.join("config.json"), serde_json::to_vec(&serde_json::json!({"fact_extraction": fact})).unwrap()).unwrap();
    };
    let lines = || fact_chain_status_lines(dir.path(), &preferences.borrow());
    // The router config, pinned by the manifest unless `pinned` says otherwise.
    let place = |router: &serde_json::Value, pinned: Option<&str>| {
        let bytes = serde_json::to_vec(router).unwrap();
        let sha = format!("{:x}", sha2::Sha256::digest(&bytes));
        std::fs::write(selector.join("router_config.json"), &bytes).unwrap();
        std::fs::write(selector.join("selector_manifest.json"),
            serde_json::to_vec(&serde_json::json!({"architecture": "kgf-finders-v2",
                "router_config_sha256": pinned.unwrap_or(&sha)})).unwrap()).unwrap();
    };
    // No config at all: both defaults, and no finder router for the mode to apply to.
    assert_eq!(lines(), ["Fact threshold mode: bins (default; no finder router)", "Fact judge: off (default)", "Fact quality levels: no finder router"]);
    // The selector's architecture decides, as at activation: none readable, a v1 or unknown one, refused.
    use fact_extraction_kit_providers::selector_package as package;
    let selector_manifest = selector.join("selector_manifest.json");
    write(serde_json::json!({"selector_package": selector}));
    assert_eq!(lines(), ["Fact threshold mode: unavailable (selector manifest is unreadable)",
        "Fact judge: unavailable (selector manifest is unreadable)",
        "Fact quality levels: unavailable (selector manifest is unreadable)"]);
    for (architecture, reason) in [("kgf-finders-v1", package::FINDERS_V1_REFUSAL),
                                   ("gliclass-template-selector-v1", package::GLICLASS_V1_REFUSAL),
                                   ("unknown-selector-v9", "unsupported selector architecture")] {
        std::fs::write(&selector_manifest, serde_json::to_vec(&serde_json::json!({"architecture": architecture})).unwrap()).unwrap();
        assert_eq!(lines(), [format!("Fact threshold mode: unavailable ({reason})"), format!("Fact judge: unavailable ({reason})"), format!("Fact quality levels: unavailable ({reason})")]);
    }
    // An Arctic selector has no finder router.
    std::fs::write(&selector_manifest, br#"{"architecture":"arctic-cls-multihead-v1"}"#).unwrap();
    // The defaults installed (an Arctic selector here, and a judge package): still off.
    write(serde_json::json!({"selector_package": selector, "judge_package": judge}));
    assert_eq!(lines(), ["Fact threshold mode: bins (default; no finder router)", "Fact judge: off (default)", "Fact quality levels: no finder router"]);
    // A setting with no router to apply to says so.
    write(serde_json::json!({"selector_package": selector, "threshold_mode": "curves"}));
    assert_eq!(lines(), ["Fact threshold mode: curves (setting; no finder router)", "Fact judge: off (default)", "Fact quality levels: no finder router"]);
    // A finder package's router config states the mode: the package.
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../FactExtractionKit/Tests/Conformance/kgf_router_config_v2.json");
    let mut router: serde_json::Value = serde_json::from_slice(&std::fs::read(&fixture).unwrap()).unwrap();
    router["threshold_mode"] = "curves".into();
    place(&router, None);
    write(serde_json::json!({"selector_package": selector, "judge_package": judge}));
    assert_eq!(lines(), ["Fact threshold mode: curves (package)", "Fact judge: off (default)", "Fact quality levels: no level map (every kind keeps its bins cut)"]);
    // The settings override and are named as such.
    write(serde_json::json!({"selector_package": selector, "judge_package": judge, "judge": "on", "threshold_mode": "bins"}));
    assert_eq!(lines(), ["Fact threshold mode: bins (setting)", "Fact judge: on (setting)", "Fact quality levels: no level map (every kind keeps its bins cut)"]);
    write(serde_json::json!({"selector_package": selector, "judge_package": judge, "judge": "off"}));
    assert_eq!(lines(), ["Fact threshold mode: curves (package)", "Fact judge: off (setting)", "Fact quality levels: no level map (every kind keeps its bins cut)"]);
    // A judge package that declares its default: on from the package, with its cut.
    std::fs::write(judge.join("judge_manifest.json"), br#"{"schema_version":2,"default_switch":"on","default_cut":0.2}"#).unwrap();
    write(serde_json::json!({"selector_package": selector, "judge_package": judge}));
    assert_eq!(lines(), ["Fact threshold mode: curves (package)",
        "Fact judge: on (package; default cut 0.2 while the floor is unset)",
        "Fact quality levels: no level map (every kind keeps its bins cut)"]);
    std::fs::write(judge.join("judge_manifest.json"), br#"{"schema_version":2}"#).unwrap();
    // A damaged selector manifest prints the reason activation gives: the architecture read's refusal first
    // (not well formed, a repeated key, no architecture), then the package load's (no pin).
    for (text, reason) in [
        (&br#"{"architecture":"kgf-finders-v2","router_config_sha256":"a","router_config_sha256":"b"}"#[..],
         "selector manifest repeats a key"),
        (&b"{}"[..], "selector manifest names no architecture"),
        (&b"\xEF\xBB\xBF{}"[..], "selector manifest is not JSON"),
        (&br#"{"architecture":"kgf-finders-v2"}"#[..], "invalid finder package manifest"),
    ] {
        std::fs::write(selector.join("selector_manifest.json"), text).unwrap();
        assert_eq!(lines(), [format!("Fact threshold mode: unavailable ({reason})"), format!("Fact judge: unavailable ({reason})"), format!("Fact quality levels: unavailable ({reason})")]);
    }
    // A router config its manifest does not pin is refused, as activation refuses it.
    place(&router, Some(&"0".repeat(64)));
    assert_eq!(lines(), ["Fact threshold mode: unavailable (invalid finder router)", "Fact judge: unavailable (invalid finder router)", "Fact quality levels: unavailable (invalid finder router)"]);
    // A router config that cannot run the effective mode, or a refused setting, is unavailable.
    router["groups"]["fact"].as_object_mut().unwrap().remove("curves");
    place(&router, None);
    assert_eq!(lines(), ["Fact threshold mode: unavailable (finder router curves mode needs groups.fact.curves)",
        "Fact judge: unavailable (finder router curves mode needs groups.fact.curves)",
        "Fact quality levels: unavailable (finder router curves mode needs groups.fact.curves)"]);
    write(serde_json::json!({"selector_package": selector, "judge": "on"}));
    assert_eq!(lines(), ["Fact threshold mode: unavailable (fact_extraction.judge on needs fact_extraction.judge_package)",
        "Fact judge: unavailable (fact_extraction.judge on needs fact_extraction.judge_package)",
        "Fact quality levels: unavailable (fact_extraction.judge on needs fact_extraction.judge_package)"]);
    // A package directory that does not exist.
    write(serde_json::json!({"selector_package": dir.join("absent")}));
    assert_eq!(lines(), ["Fact threshold mode: unavailable (fact_extraction.selector_package must be an absolute directory)",
        "Fact judge: unavailable (fact_extraction.selector_package must be an absolute directory)",
        "Fact quality levels: unavailable (fact_extraction.selector_package must be an absolute directory)"]);
}
