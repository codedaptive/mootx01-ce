// codechi:test zit
use std::path::Path;

use super::judge_refusal::judge_refusal;
use crate::process_model_runtime::{fact_finders_runtime, load_judge_package, native_package_fixtures};
use crate::test_scratch::ScratchDir;

#[test]
fn judge_refusal_reports_the_stage_and_reason() {
    let fixture = ScratchDir::new("installed-judge-refusal");
    std::fs::create_dir_all(fixture.path()).unwrap();
    let root = fixture.canonical();
    let (selector, digest) = fact_finders_runtime::test_package(&root);
    let matching = native_package_fixtures::judge_package(&root, "judge", &digest, 0.4);
    let other_digest = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    assert_ne!(other_digest, digest);
    let mismatched = native_package_fixtures::judge_package(&root, "mismatched", other_digest, 0.4);
    let no_selector = root.join("no-selector");
    std::fs::create_dir_all(&no_selector).unwrap();
    let cases: [(&str, &Path, &Path, (&str, &str)); 2] = [
        ("selector without manifest", &matching, &no_selector,
            ("selector package's template library", "selector manifest is unreadable")),
        ("template digest differs", &mismatched, &selector,
            ("judge package", "invalid request: judge template_sha256 differs from the selector library digest")),
    ];
    for (name, judge, selector, expected) in cases {
        let actual = judge_refusal(load_judge_package(judge, selector).err().unwrap());
        assert_eq!((actual.0, actual.1.as_str()), expected, "row: {name}");
    }
}
