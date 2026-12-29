use std::collections::BTreeMap;
use std::path::PathBuf;

use cognition_kit::composed_recall::ComposedRecallConfig;
use genius_locus_kit::composed_recall_operators::ScoreSignal;
use serde::Deserialize;

// MARK: - The shared executor cases

#[derive(Deserialize)]
pub(crate) struct FilterSpec {
    pub(crate) admit_superseded: bool,
    pub(crate) event_before: Option<i64>,
}

#[derive(Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Trace {
    pub(crate) gathered: usize,
    pub(crate) bounded: usize,
    pub(crate) units: usize,
    pub(crate) after_threshold: usize,
    pub(crate) picked: usize,
}

#[derive(Deserialize)]
pub(crate) struct Expected {
    pub(crate) units: Vec<Vec<String>>,
    pub(crate) replaced_by: Vec<Option<usize>>,
    pub(crate) bodies: Vec<Vec<String>>,
    pub(crate) cut: Vec<Option<String>>,
    pub(crate) scores: Vec<BTreeMap<String, f64>>,
    pub(crate) absent: Vec<ScoreSignal>,
    pub(crate) withheld: usize,
    pub(crate) trace: Trace,
}

#[derive(Deserialize)]
pub(crate) struct Case {
    pub(crate) name: String,
    pub(crate) filter: FilterSpec,
    pub(crate) as_of: Option<i64>,
    pub(crate) span: bool,
    pub(crate) config: ComposedRecallConfig,
    pub(crate) expected: Expected,
}

#[derive(Deserialize)]
pub(crate) struct Refusal {
    pub(crate) name: String,
    pub(crate) config: ComposedRecallConfig,
    pub(crate) as_of: Option<i64>,
    pub(crate) parameter: String,
    pub(crate) reason: String,
}

#[derive(Deserialize)]
pub(crate) struct Cases {
    pub(crate) wire: ComposedRecallConfig,
    pub(crate) undecodable: Vec<serde_json::Value>,
    pub(crate) cases: Vec<Case>,
    pub(crate) refusals: Vec<Refusal>,
    pub(crate) absent_refusal: Refusal,
}

pub(crate) fn cases() -> Cases {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/CognitionKitTests/Fixtures/composed_recall_cases.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("read cases")).expect("cases parse")
}
