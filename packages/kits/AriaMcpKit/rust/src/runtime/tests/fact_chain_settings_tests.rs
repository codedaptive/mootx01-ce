// codechi:test rit
use crate::runtime::*;
use crate::test_scratch::ScratchDir;

use super::support::split;

/// The extractor unit row: unset is the GPU,
/// `gpu` and `neural_engine` as stored, anything else refused naming the
/// key, through the settings as the resident reads them.
#[test]
fn the_extractor_unit_row_reads_and_refuses() {
    use fact_extraction_kit::FactComputeUnit::{Gpu, NeuralEngine};
    let read = |fact: serde_json::Value| {
        let (fact, preferences) = split(fact);
        fact_chain_settings(Some(&serde_json::json!({"fact_extraction": fact})), &preferences).map(|s| s.extractor_unit)
    };
    assert_eq!(read(serde_json::json!({})), Ok(Gpu));
    assert_eq!(read(serde_json::json!({"extractor_unit": "gpu"})), Ok(Gpu));
    assert_eq!(read(serde_json::json!({"extractor_unit": "neural_engine"})), Ok(NeuralEngine));
    for invalid in ["neural-engine", "cpu", "GPU"] {
        assert_eq!(read(serde_json::json!({"extractor_unit": invalid})),
            Err("fact_extraction.extractor_unit must be gpu or neural_engine"));
    }
    // The process setting the Tiny's factory reads.
    crate::process_model_runtime::set_tiny_unit(NeuralEngine);
    assert_eq!(crate::process_model_runtime::tiny_unit(), NeuralEngine);
    crate::process_model_runtime::set_tiny_unit(Gpu);
}

#[test]
fn fact_chain_settings_read_the_packages_and_the_stage_switches() {
    use fact_extraction_kit::FactRouterThresholdMode::{Bins, Curves};
    use fact_extraction_kit::FactSettingSource;
    let dir = ScratchDir::new("fact-packages");
    let (selector, judge) = (dir.join("selector"), dir.join("judge"));
    std::fs::create_dir_all(&selector).unwrap();
    std::fs::create_dir_all(&judge).unwrap();
    // A judge manifest that declares no defaults (the stand-in heads).
    std::fs::write(judge.join("judge_manifest.json"), br#"{"schema_version":2}"#).unwrap();
    let config = |fact: serde_json::Value| serde_json::json!({"fact_extraction": fact});
    let read = |fact: serde_json::Value| {
        let (fact, preferences) = split(fact);
        fact_chain_settings(Some(&config(fact)), &preferences)
    };
    let none = FactChainSettings { selector_package: None, judge_package: None, judge_switch: FactJudgeSwitch::Off,
        judge_source: FactSettingSource::Default, judge_default_cut: None, threshold_mode: None,
        extractor_unit: fact_extraction_kit::FactComputeUnit::Gpu };
    assert_eq!(fact_chain_settings(None, &FactChainPreferences::default()), Ok(none.clone()));
    assert_eq!(read(serde_json::json!({})), Ok(none.clone()));
    let selected = FactChainSettings { selector_package: Some(selector.clone()), ..none.clone() };
    assert_eq!(read(serde_json::json!({"selector_package": selector})), Ok(selected.clone()));
    // The defaults: a judge package that declares nothing, installed, no switch: off, its package unused.
    assert_eq!(read(serde_json::json!({"selector_package": selector, "judge_package": judge})), Ok(selected.clone()));
    assert_eq!(read(serde_json::json!({"selector_package": selector, "judge_package": judge, "judge": "off"})),
        Ok(FactChainSettings { judge_source: FactSettingSource::Setting, ..selected.clone() }));
    // On runs the installed package.
    let on = FactChainSettings { judge_package: Some(judge.clone()), judge_switch: FactJudgeSwitch::On,
        judge_source: FactSettingSource::Setting, ..selected.clone() };
    assert_eq!(read(serde_json::json!({"selector_package": selector, "judge_package": judge, "judge": "on"})), Ok(on.clone()));
    // On without a package is refused, and so is any other value.
    assert_eq!(read(serde_json::json!({"selector_package": selector, "judge": "on"})),
        Err("fact_extraction.judge on needs fact_extraction.judge_package"));
    for invalid in [serde_json::json!("ON"), serde_json::json!(true), serde_json::Value::Null, serde_json::json!("")] {
        assert_eq!(read(serde_json::json!({"selector_package": selector, "judge_package": judge, "judge": invalid})),
            Err("fact_extraction.judge must be on or off"));
    }
    // A package that declares `default_switch: on` and `default_cut: 0.2` (the chosen judge): on from
    // the package, with its cut; the setting still wins both ways, and `on` keeps the package's cut.
    std::fs::write(judge.join("judge_manifest.json"), br#"{"schema_version":2,"default_switch":"on","default_cut":0.2}"#).unwrap();
    let fact = serde_json::json!({"selector_package": selector, "judge_package": judge});
    assert_eq!(read(fact.clone()), Ok(FactChainSettings { judge_source: FactSettingSource::Package,
        judge_default_cut: Some(0.2), ..on.clone() }));
    let mut off = fact.clone(); off["judge"] = "off".into();
    assert_eq!(read(off), Ok(FactChainSettings { judge_source: FactSettingSource::Setting, ..selected.clone() }));
    let mut explicit = fact.clone(); explicit["judge"] = "on".into();
    assert_eq!(read(explicit), Ok(FactChainSettings { judge_default_cut: Some(0.2), ..on.clone() }));
    // -0 reads as 0 in both ports, so the floor and the status text are one value.
    std::fs::write(judge.join("judge_manifest.json"), br#"{"schema_version":2,"default_switch":"on","default_cut":-0.0}"#).unwrap();
    let cut = read(fact.clone()).unwrap().judge_default_cut.unwrap();
    assert!(cut == 0.0 && cut.is_sign_positive());
    // A long cut is read to the correctly rounded double, the bits Swift reads.
    for (literal, bits) in [("0.005730759585157365", 0x3f7779230ffde89bu64), ("0.029558092882210586", 0x3f9e447a090b7e87u64)] {
        std::fs::write(judge.join("judge_manifest.json"),
            format!(r#"{{"schema_version":2,"default_switch":"on","default_cut":{literal}}}"#)).unwrap();
        assert_eq!(read(fact.clone()).unwrap().judge_default_cut.unwrap().to_bits(), bits, "{literal}");
    }
    // A package that declares off is off from the package; a cut alone does not turn it on.
    std::fs::write(judge.join("judge_manifest.json"), br#"{"schema_version":2,"default_switch":"off","default_cut":0.3}"#).unwrap();
    assert_eq!(read(fact.clone()), Ok(FactChainSettings { judge_source: FactSettingSource::Package, ..selected.clone() }));
    std::fs::write(judge.join("judge_manifest.json"), br#"{"schema_version":2,"default_cut":0.3}"#).unwrap();
    assert_eq!(read(fact.clone()), Ok(selected.clone()));
    // Declared values out of rule refuse, naming the field; an unreadable manifest refuses too.
    for (manifest, reason) in [
        (r#"{"default_switch":"yes"}"#, "judge manifest default_switch must be on or off"),
        (r#"{"default_switch":true}"#, "judge manifest default_switch must be on or off"),
        (r#"{"default_cut":1.5}"#, "judge manifest default_cut must be a number from 0 to 1"),
        (r#"{"default_cut":-0.1}"#, "judge manifest default_cut must be a number from 0 to 1"),
        (r#"{"default_cut":true}"#, "judge manifest default_cut must be a number from 0 to 1"),
        (r#"{"default_cut":"0.2"}"#, "judge manifest default_cut must be a number from 0 to 1"),
        // Zero written with an exponent is not well formed in either port.
        (r#"{"default_switch":"on","default_cut":0e1}"#, "judge manifest is invalid"),
        (r#"[]"#, "judge manifest is invalid"),
        (r#"{"default_switch":"off","default_switch":"on"}"#, "judge manifest is invalid"),
        // Text Foundation reads and serde_json does not, and nesting past the shared limit: refused alike,
        // so neither port turns the judge on.
        ("\u{FEFF}{\"schema_version\":2,\"default_switch\":\"on\"}", "judge manifest is invalid"),
        (r#"{"schema_version":2,"default_switch":"on",}"#, "judge manifest is invalid"),
    ] {
        std::fs::write(judge.join("judge_manifest.json"), manifest).unwrap();
        assert_eq!(read(fact.clone()), Err(reason), "{manifest}");
    }
    let limit = fact_extraction_kit::JSON_MAXIMUM_NESTING;
    let nested = format!(r#"{{"default_switch":"on","x":{}{}}}"#, "[".repeat(limit), "]".repeat(limit));
    std::fs::write(judge.join("judge_manifest.json"), &nested).unwrap();
    assert_eq!(read(fact.clone()), Err("judge manifest is invalid"));
    std::fs::remove_file(judge.join("judge_manifest.json")).unwrap();
    assert_eq!(read(fact.clone()), Err("judge manifest is unreadable"));
    // With the setting off the manifest is not read, so it cannot refuse the config.
    let mut off = fact.clone(); off["judge"] = "off".into();
    assert!(read(off).is_ok());
    std::fs::write(judge.join("judge_manifest.json"), br#"{"schema_version":2}"#).unwrap();
    // The threshold mode: absent leaves the package's, bins or curves set it, anything else refuses.
    assert_eq!(read(serde_json::json!({"threshold_mode": "bins"})), Ok(FactChainSettings { threshold_mode: Some(Bins), ..none.clone() }));
    assert_eq!(read(serde_json::json!({"threshold_mode": "curves"})), Ok(FactChainSettings { threshold_mode: Some(Curves), ..none.clone() }));
    for invalid in [serde_json::json!("learned"), serde_json::json!("Bins"), serde_json::json!(1), serde_json::Value::Null] {
        assert_eq!(read(serde_json::json!({"threshold_mode": invalid})), Err("fact_extraction.threshold_mode must be bins or curves"));
    }
    // A judge package without a selector is refused whatever the switch says.
    for switch in [None, Some("off"), Some("on")] {
        let mut fact = serde_json::json!({"judge_package": judge});
        if let Some(switch) = switch { fact["judge"] = switch.into(); }
        assert_eq!(read(fact), Err("fact_extraction.judge_package needs fact_extraction.selector_package"));
    }
    for invalid in [serde_json::json!("relative/judge"), serde_json::json!(false), serde_json::Value::Null,
                    serde_json::json!(""), serde_json::json!(dir.join("absent"))] {
        assert_eq!(read(serde_json::json!({"selector_package": selector, "judge_package": invalid})),
            Err("fact_extraction.judge_package must be an absolute directory"));
        assert_eq!(read(serde_json::json!({"selector_package": invalid})),
            Err("fact_extraction.selector_package must be an absolute directory"));
    }
    // The order both ports keep: a package error before a switch error.
    assert_eq!(read(serde_json::json!({"selector_package": "relative", "judge": "maybe", "threshold_mode": "x"})),
        Err("fact_extraction.selector_package must be an absolute directory"));
    assert_eq!(read(serde_json::json!({"judge": "maybe", "threshold_mode": "x"})), Err("fact_extraction.judge must be on or off"));
    assert_eq!(fact_chain_settings(Some(&serde_json::json!([])), &FactChainPreferences::default()),
        Err("fact extraction configuration must be an object"));
    assert_eq!(fact_chain_settings(Some(&serde_json::json!({"fact_extraction": "on"})), &FactChainPreferences::default()),
        Err("fact_extraction configuration must be an object"));
}
