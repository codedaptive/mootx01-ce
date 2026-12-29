// Shared setup for the composed-recall operator tests: the fixture JSON shapes
// and the loader. The fixture's lookups and builders are in `fixture.rs`.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use genius_locus_kit::composed_recall_operators::{
    PickMode, ScoreAggregate, ScoreSignal, SequenceKey, SplitRule, UnitOrder, UnitThreshold,
};
use serde::Deserialize;

use super::whole_seconds::WholeSeconds;

#[derive(Deserialize, Clone)]
pub(super) struct DrawerSpec {
    pub(super) key: String,
    pub(super) id: String,
    pub(super) wing: String,
    pub(super) room: String,
    pub(super) offset: i64,
    pub(super) state: String,
    pub(super) lineage_of: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct EdgeSpec {
    pub(super) kind: String,
    pub(super) source: String,
    pub(super) target: String,
}

#[derive(Deserialize)]
pub(super) struct OrderCase {
    pub(super) name: String,
    pub(super) rows: Vec<String>,
    pub(super) key: SequenceKey,
    pub(super) tunnels: Vec<EdgeSpec>,
    pub(super) newest_first: bool,
    pub(super) expected: Vec<String>,
}

#[derive(Deserialize)]
pub(super) struct SplitCase {
    pub(super) name: String,
    pub(super) rows: Vec<String>,
    pub(super) rule: SplitRule,
    pub(super) tunnels: Vec<EdgeSpec>,
    pub(super) expected: Vec<Vec<String>>,
}

#[derive(Deserialize)]
pub(super) struct OrderUnitsCase {
    pub(super) name: String,
    pub(super) units: Vec<Vec<String>>,
    pub(super) by: UnitOrder,
    pub(super) newest_first: bool,
    pub(super) expected: Vec<Vec<String>>,
}

#[derive(Deserialize)]
pub(super) struct ScoreCase {
    pub(super) name: String,
    pub(super) units: Vec<Vec<String>>,
    pub(super) signal: ScoreSignal,
    pub(super) member_scores: HashMap<String, f64>,
    pub(super) aggregate: ScoreAggregate,
    pub(super) expected: Vec<f64>,
}

#[derive(Deserialize)]
pub(super) struct ThresholdUnitSpec {
    pub(super) members: Vec<String>,
    pub(super) scores: BTreeMap<String, f64>,
}

#[derive(Deserialize)]
pub(super) struct ThresholdCase {
    pub(super) name: String,
    pub(super) ops: Vec<UnitThreshold>,
    pub(super) as_of: Option<i64>,
    pub(super) expected: Vec<usize>,
}

#[derive(Deserialize)]
pub(super) struct RefusalCase {
    pub(super) name: String,
    pub(super) ops: Vec<UnitThreshold>,
    pub(super) as_of: Option<i64>,
    pub(super) error: String,
}

#[derive(Deserialize)]
pub(super) struct RevisionCase {
    pub(super) name: String,
    pub(super) units: Vec<Vec<String>>,
    pub(super) tunnels: Vec<EdgeSpec>,
    pub(super) drawers: Vec<String>,
    pub(super) expected: Vec<Option<usize>>,
}

#[derive(Deserialize)]
pub(super) struct PickCase {
    pub(super) name: String,
    pub(super) replaced_by: Vec<Option<usize>>,
    pub(super) mode: PickMode,
    pub(super) limit: usize,
    pub(super) expected: Vec<usize>,
}

#[derive(Deserialize)]
pub(super) struct Operators {
    pub(super) order: Vec<OrderCase>,
    pub(super) split: Vec<SplitCase>,
    pub(super) order_units: Vec<OrderUnitsCase>,
    pub(super) score_units: Vec<ScoreCase>,
    pub(super) threshold_units: Vec<ThresholdUnitSpec>,
    pub(super) threshold: Vec<ThresholdCase>,
    pub(super) threshold_refusals: Vec<RefusalCase>,
    pub(super) revisions: Vec<RevisionCase>,
    pub(super) pick_units: Vec<Vec<String>>,
    pub(super) pick: Vec<PickCase>,
    pub(super) codec: Vec<serde_json::Map<String, serde_json::Value>>,
    pub(super) whole_seconds: WholeSeconds,
}

#[derive(Deserialize)]
pub(super) struct Fixture {
    pub(super) base_time: i64,
    pub(super) drawers: Vec<DrawerSpec>,
    pub(super) operators: Operators,
}

fn path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../Tests/Conformance/composed_recall_vectors.json")
}

pub(super) fn load() -> Fixture {
    let raw = std::fs::read_to_string(path()).expect("read composed_recall_vectors.json");
    serde_json::from_str(&raw).expect("fixture JSON must parse")
}
