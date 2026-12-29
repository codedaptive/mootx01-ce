use std::path::Path;

use super::support::{entry_for, finder_source, sha, tarball_of};
use crate::commands::models::ManifestEntry;

pub(super) fn finders_and_stub_judge(root: &Path, default_switch: Option<&str>) -> (ManifestEntry, ManifestEntry) {
    let (finders, digest) = finder_source(root);
    let judge = root.join("judge-source");
    std::fs::create_dir_all(&judge).unwrap();
    let table = br#"{"default_confidence":0.4,"entries":[]}"#;
    std::fs::write(judge.join("stub_judge_table.json"), table).unwrap();
    let mut manifest = serde_json::json!({"schema_version": 2,
        "architecture": "stub-judge-v1", "prompt_format": "judge-prompt-v1", "template_sha256": digest,
        "files_sha256": {"stub_judge_table.json": sha(table)}});
    if let Some(switch) = default_switch { manifest["default_switch"] = switch.into(); }
    std::fs::write(judge.join("judge_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
    let (finders_tar, finders_pins) = tarball_of(root, "finders", &finders);
    let (judge_tar, judge_pins) = tarball_of(root, "judge", &judge);
    (entry_for("kgf-finders", "finder", &finders_tar, finders_pins), entry_for("kgf-judge", "judge", &judge_tar, judge_pins))
}
