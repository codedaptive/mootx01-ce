// codechi:test rit
//! `admit_judge` over the stub judge `fact_judge_runtime`'s tests build.

use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;

use fact_extraction_kit::FactJudgeCandidate;
use model_runtime_kit::{now_millis, ClassificationRequest, RuntimeLabel};
use uuid::Uuid;

use super::*;
use crate::fact_judge_runtime::TRUE_LABEL;

/// The stub judge (`fact_judge_runtime`'s tests build the same, privately):
/// its table scores `sea` at 0.75 and every other candidate at 0.25, and its
/// manifest pins the template digest `t`. Returns the descriptor
/// `fact_judge_runtime::descriptor` gives that package.
fn stub_judge(root: &Path) -> ModelPackageDescriptor {
    use crate::fact_judge_package::STUB_JUDGE_TABLE_NAME;
    use sha2::{Digest, Sha256};
    std::fs::create_dir_all(root).unwrap();
    let table = br#"{"default_confidence":0.25,"entries":[{"template":"sea","fields":{},"confidence":0.75}]}"#;
    std::fs::write(root.join(STUB_JUDGE_TABLE_NAME), table).unwrap();
    let manifest = serde_json::json!({"schema_version":2,"architecture":"stub-judge-v1","prompt_format":"stub",
        "template_sha256":"t","files_sha256":{"stub_judge_table.json":format!("{:x}", Sha256::digest(table))}});
    std::fs::write(root.join(JUDGE_MANIFEST_NAME), serde_json::to_vec(&manifest).unwrap()).unwrap();
    let package = FactJudgePackage::load(root, "t").unwrap();
    fact_judge_runtime::descriptor(&package).unwrap()
}

/// The classification `RuntimeFactJudge::score` sends for `template`.
fn judge_request(template: &str) -> ClassificationRequest {
    use crate::fact_judge_runtime::{Payload, TASK_RECIPE};
    let candidate = FactJudgeCandidate { template: template.into(), variant: None, fields: BTreeMap::new() };
    ClassificationRequest { request_id: Uuid::new_v4(), text: Payload::text(&candidate, "span"),
        labels: vec![RuntimeLabel { id: TRUE_LABEL.into(), text: TRUE_LABEL.into() }], multi_label: true,
        task_recipe: TASK_RECIPE.into(), limit: 1, deadline_millis: now_millis() + 600_000 }
}

/// The judge is admitted from its package on disk against the digest sent, and
/// scores as its table says.
#[test]
fn a_judge_is_admitted_from_its_package() {
    let dir = tempfile::tempdir().unwrap();
    let descriptor = stub_judge(&dir.path().join("judge"));
    let mut backend = admit_judge(&descriptor, Some("t")).expect("a judge admitted from its own package");
    let scored = backend.classify(&judge_request("sea"), &AtomicBool::new(false)).expect("the judge scores sea");
    assert_eq!(scored.scores.len(), 1);
    assert_eq!(scored.scores[0].label_id, TRUE_LABEL);
    assert_eq!(scored.scores[0].value, 0.75);
}

/// Each refusal, by row: no digest and a digest the manifest does not pin are
/// `UnsupportedPackage`; a package id its fields do not derive is refused by
/// `validate_assets` (`UnsupportedPackage`) before the package is read; a
/// descriptor naming another revision than the package on disk derives its
/// own id, but the package's descriptor differs: `AssetMismatch`.
#[test]
fn a_judge_admission_refuses_each_mismatch() {
    let altered = |d: &mut ModelPackageDescriptor| d.package_id = "altered".into();
    let revised = |d: &mut ModelPackageDescriptor| {
        d.checkpoint_revision = "another-revision".into();
        d.package_id = d.derived_package_id().unwrap();
    };
    let unchanged = |_: &mut ModelPackageDescriptor| {};
    let rows: [(&str, Option<&str>, &dyn Fn(&mut ModelPackageDescriptor), RuntimeFailure); 4] = [
        ("no digest", None, &unchanged, RuntimeFailure::UnsupportedPackage),
        ("unpinned digest", Some("wrong"), &unchanged, RuntimeFailure::UnsupportedPackage),
        ("altered id", Some("t"), &altered, RuntimeFailure::UnsupportedPackage),
        ("another revision", Some("t"), &revised, RuntimeFailure::AssetMismatch),
    ];
    for (name, digest, change, expected) in rows {
        let dir = tempfile::tempdir().unwrap();
        let mut descriptor = stub_judge(&dir.path().join("judge"));
        change(&mut descriptor);
        assert_eq!(admit_judge(&descriptor, digest).err(), Some(expected), "{name}");
    }
}
