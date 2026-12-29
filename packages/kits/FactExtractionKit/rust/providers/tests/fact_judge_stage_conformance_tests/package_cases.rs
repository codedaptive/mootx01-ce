// codechi:test rit
use fact_extraction_kit::*;
use fact_extraction_kit_providers::fact_judge_package::{JUDGE_MANIFEST_NAME, STUB_JUDGE_TABLE_NAME};
use fact_extraction_kit_providers::FactJudgePackage;

use super::support::{digest, package, sha, vector};

#[test]
fn every_package_case_is_accepted_or_refused_as_the_vector_states() {
    for case in vector()["package_cases"].as_array().unwrap() {
        let root = package(case);
        let loaded = FactJudgePackage::load(&root, &digest());
        if case["valid"].as_bool().unwrap() {
            let package = loaded.unwrap_or_else(|e| panic!("{}: {e}", case["name"]));
            assert_eq!(package.identity, sha(&std::fs::read(root.join(JUDGE_MANIFEST_NAME)).unwrap()));
            assert_eq!(package.prompt_format, "judge-prompt-v1");
            assert_eq!(package.template_sha256, digest());
        } else {
            assert!(matches!(loaded, Err(FactExtractionError::InvalidRequest(_))), "{}", case["name"]);
        }
        std::fs::remove_dir_all(&root).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_in_the_package_refuses_it() {
    let root = package(&serde_json::json!({}));
    std::os::unix::fs::symlink(root.join(STUB_JUDGE_TABLE_NAME), root.join("link.json")).unwrap();
    assert!(matches!(
        FactJudgePackage::load(&root, &digest()),
        Err(FactExtractionError::InvalidRequest(reason)) if reason == "judge package holds a non-regular entry"
    ));
    std::fs::remove_dir_all(&root).unwrap();
}
