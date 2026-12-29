use std::collections::BTreeMap;
use std::path::PathBuf;

use super::cases::cases;
use super::records::{labels, result_record};
use super::support::fixtures;

/// Every case of every fixture, recorded.
fn capture() -> BTreeMap<String, serde_json::Value> {
    let mut out = BTreeMap::new();
    for fixture in fixtures() {
        let (labels, latest) = labels(&fixture);
        let mut now = latest + 1_000;
        for (case, request) in cases(&fixture) {
            let result = fixture.coord.recall_scored(&fixture.handle, request, now).map_err(|e| format!("{e:?}"));
            out.insert(format!("{} | {case}", fixture.name), result_record(&result, &labels));
            now += 100_000;
        }
    }
    out
}

fn golden_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/recall_outputs.json")
}

/// One case per line, so a moved output is a one-line diff.
fn render(capture: &BTreeMap<String, serde_json::Value>) -> String {
    let lines: Vec<String> = capture.iter()
        .map(|(k, v)| format!("  {}: {}", serde_json::to_string(k).unwrap(), serde_json::to_string(v).unwrap()))
        .collect();
    format!("{{\n{}\n}}\n", lines.join(",\n"))
}

#[test]
fn recall_outputs_match_the_golden() {
    let observed = capture();
    // A label no estate row carries would make the record depend on a
    // random id; every hit must be one of the fixture's rows.
    let rendered = render(&observed);
    assert!(!rendered.contains("\"unlabelled\""), "a hit carries an id no fixture row has");
    if std::env::var("RECALL_GOLDEN_WRITE").as_deref() == Ok("1") {
        std::fs::create_dir_all(golden_path().parent().unwrap()).expect("golden dir");
        std::fs::write(golden_path(), &rendered).expect("write golden");
        return;
    }
    let golden_raw = std::fs::read_to_string(golden_path())
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", golden_path().display()));
    let golden: BTreeMap<String, serde_json::Value> = serde_json::from_str(&golden_raw).expect("golden parses");
    let mut moved = Vec::new();
    for (case, expected) in &golden {
        match observed.get(case) {
            Some(actual) if actual == expected => {}
            Some(actual) => moved.push(format!("{case}\n  golden:   {expected}\n  observed: {actual}")),
            None => moved.push(format!("{case}: no longer captured")),
        }
    }
    for case in observed.keys().filter(|k| !golden.contains_key(*k)) {
        moved.push(format!("{case}: not in the golden"));
    }
    assert!(moved.is_empty(), "{} of {} recall outputs moved:\n{}", moved.len(), golden.len(), moved.join("\n"));
    assert_eq!(rendered, golden_raw, "the golden file is byte-identical to the capture");
}
