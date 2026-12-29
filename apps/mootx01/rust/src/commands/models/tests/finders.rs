// codechi:test rit
//! commands/models/tests/finders.rs — finder packages: the GLiClass member rules and the defaults order
//! that validates a judge against the installed finders.

use serde_json::Value;

use super::finders_and_stub_judge::finders_and_stub_judge;
use super::support::{entry_for, extractor_files, finder_source, receipt, setup, tarball_of, WEIGHTS_ID};
use crate::commands::models::{status_lines, InstallOutcome, ModelsManifest};

#[test]
fn finder_install_refuses_a_schema_one_gliclass_member_and_installs_a_first_pooling_one() {
    use fact_extraction_kit_providers::{FactFinderPackage, gliclass_runtime::ClassTokenPooling};

    let s = setup("finders-first-pooling", &extractor_files(Some(&receipt(WEIGHTS_ID))), None, WEIGHTS_ID);
    let (finders, _) = finder_source(&s.root);
    let member_path = finders.join("factoid_gliclass/member_manifest.json");
    let valid_bytes = std::fs::read(&member_path).unwrap();
    let installed = s.installer.models_dir().join("kgf-finders");
    for (name, schema_version, pooling) in [
        ("schema-one", 1, Some("first")),
        ("missing-pooling", 2, None),
        ("bad-pooling", 2, Some("last")),
    ] {
        let mut member: Value = serde_json::from_slice(&valid_bytes).unwrap();
        member["schema_version"] = schema_version.into();
        if let Some(pooling) = pooling {
            member["class_token_pooling"] = pooling.into();
        } else {
            member.as_object_mut().unwrap().remove("class_token_pooling");
        }
        std::fs::write(&member_path, serde_json::to_vec(&member).unwrap()).unwrap();
        assert_eq!(FactFinderPackage::load(&finders, None).unwrap_err(),
            "invalid GLiClass finder member", "{name}");
        let (tar, pins) = tarball_of(&s.root, &format!("finders-{name}"), &finders);
        let entry = entry_for("kgf-finders", "finder", &tar, pins);
        match s.installer.install(&entry, None) {
            InstallOutcome::Refused { id, reason } => {
                assert_eq!(id, "kgf-finders");
                assert_eq!(reason, "the package does not validate: invalid GLiClass finder member", "{name}");
            }
            other => panic!("{name} must refuse the GLiClass member: {other:?}"),
        }
        assert!(!installed.exists(), "{name}");
    }
    std::fs::write(&member_path, valid_bytes).unwrap();
    let (tar, pins) = tarball_of(&s.root, "finders-first", &finders);
    let entry = entry_for("kgf-finders", "finder", &tar, pins);
    let outcome = s.installer.install(&entry, None);
    assert!(matches!(&outcome, InstallOutcome::Installed { id, .. } if id == "kgf-finders"), "{outcome:?}");
    assert_eq!(aria_mcp::process_model_runtime::validate_installed_package(
        "finder", &installed, None), Ok(None));
    let package = FactFinderPackage::load(&installed, None).unwrap();
    let members = package.members();
    let member = members.iter().find(|member| member.seed.name == "factoid_gliclass").unwrap();
    let manifest = member.seed.gliclass.as_ref().unwrap();
    assert_eq!(manifest.schema_version, 2);
    assert_eq!(manifest.class_token_pooling, ClassTokenPooling::First);
}

#[test]
fn defaults_install_the_finders_then_a_judge_validated_against_them() {
    let no_weights_receipt = r#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":4007839856}"#;
    let s = setup("finders", &extractor_files(Some(no_weights_receipt)), None, WEIGHTS_ID);
    let (finders_entry, judge_entry) = finders_and_stub_judge(&s.root, Some("on"));
    let manifest = ModelsManifest { packages: vec![judge_entry, s.entry.clone(), finders_entry] };
    let outcomes = s.installer.install_defaults(&manifest);
    assert!(outcomes.iter().all(InstallOutcome::succeeded), "{outcomes:?}");
    let ids: Vec<&str> = outcomes.iter().map(|outcome| match outcome {
        InstallOutcome::Installed { id, .. } => id.as_str(),
        other => panic!("{other:?}"),
    }).collect();
    assert_eq!(ids, ["kgf-finders", "kgf-tiny-q4", "kgf-judge"]);
    let config: Value = serde_json::from_slice(&std::fs::read(s.settings.join("config.json")).unwrap()).unwrap();
    assert_eq!(config["fact_extraction"]["selector_package"], s.settings.join("models/kgf-finders").display().to_string());
    assert_eq!(config["fact_extraction"]["judge_package"], s.settings.join("models/kgf-judge").display().to_string());
    assert_eq!(config["fact_extraction"]["onnx_asset"], s.settings.join("models/kgf-tiny-q4").display().to_string());
    assert_eq!(config["fact_extraction"]["tokenizer"], s.settings.join("models/kgf-tiny-q4/tokenizer.json").display().to_string());
    assert_eq!(status_lines(&s.settings), vec![
        format!("  kgf-finders (finder, candle): weights {WEIGHTS_ID}"),
        format!("  kgf-judge (judge, candle): weights {WEIGHTS_ID}"),
        format!("  kgf-tiny-q4 (extractor, onnx): weights {WEIGHTS_ID}")]);
    assert!(config["fact_extraction"].get("judge").is_none(), "{config}");
    assert_eq!(aria_mcp::runtime::fact_chain_status_lines(&s.settings, &Default::default())[1], "Fact judge: on (package)");
}
