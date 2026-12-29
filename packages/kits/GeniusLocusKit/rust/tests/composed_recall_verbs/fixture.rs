//! The decoded shape of ../Tests/Conformance/composed_recall_vectors.json and
//! its key/id/time lookups.
//! Past 150 lines: the decoded shape of one JSON fixture: its record types and lookups are read
//! together.

use std::collections::BTreeMap;
use std::path::PathBuf;

use genius_locus_kit::composed_recall_operators::{
    ComposedRow, ComposedUnit, ScoreAggregate, ScoreSignal,
};
use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub(super) struct Row {
    pub(super) index: u32,
    pub(super) int8: Vec<i8>,
    pub(super) scale: f32,
}

#[derive(Deserialize, Clone)]
pub(super) struct DrawerSpec {
    pub(super) key: String,
    pub(super) id: String,
    pub(super) wing: String,
    pub(super) room: String,
    pub(super) offset: i64,
    pub(super) content: String,
    pub(super) state: String,
    pub(super) lineage_of: Option<String>,
    pub(super) sensitivity: String,
    pub(super) span_indexed: bool,
    pub(super) rows: Vec<Row>,
}

#[derive(Deserialize)]
pub(super) struct TunnelSpec {
    pub(super) id: String,
    pub(super) kind: String,
    pub(super) source: String,
    pub(super) target: String,
    pub(super) offset: i64,
    pub(super) tombstoned: bool,
}

#[derive(Deserialize)]
pub(super) struct FactSpec {
    pub(super) id: String,
    pub(super) subject: String,
    pub(super) predicate: String,
    pub(super) object: String,
    pub(super) search_projection: String,
    pub(super) rows: Vec<Row>,
}

#[derive(Deserialize)]
pub(super) struct ChainWalkCase {
    pub(super) name: String,
    pub(super) anchors: Vec<String>,
    pub(super) kinds: Vec<i64>,
    pub(super) direction: String,
    pub(super) depth: usize,
    pub(super) ceiling: usize,
    pub(super) expected: Vec<String>,
}

#[derive(Deserialize)]
pub(super) struct FilterSpec {
    pub(super) event_before: Option<i64>,
    pub(super) event_after: Option<i64>,
}

#[derive(Deserialize, Debug, PartialEq)]
pub(super) struct BoundRow {
    pub(super) key: String,
    pub(super) offset: i64,
    pub(super) wing: String,
    pub(super) room: String,
}

#[derive(Deserialize)]
pub(super) struct BoundCase {
    pub(super) name: String,
    pub(super) ids: Vec<String>,
    pub(super) filter: FilterSpec,
    pub(super) expected: Vec<BoundRow>,
}

#[derive(Deserialize)]
pub(super) struct AmongCase {
    pub(super) name: String,
    pub(super) ids: Vec<String>,
    pub(super) kinds: Vec<i64>,
    pub(super) expected: Vec<String>,
}

#[derive(Deserialize)]
pub(super) struct SpanScoresCase {
    pub(super) ids: Vec<String>,
    pub(super) expected: BTreeMap<String, f64>,
}

#[derive(Deserialize)]
pub(super) struct VerbScoreCase {
    pub(super) signal: ScoreSignal,
    pub(super) units: Vec<Vec<String>>,
    pub(super) aggregate: ScoreAggregate,
    pub(super) expected: Vec<f64>,
}

#[derive(Deserialize)]
pub(super) struct RevisionVerbCase {
    pub(super) units: Vec<Vec<String>>,
    pub(super) expected: Vec<Option<usize>>,
}

#[derive(Deserialize)]
pub(super) struct HydratedUnit {
    pub(super) bodies: Vec<String>,
    pub(super) cut: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct HydrateCase {
    pub(super) units: Vec<Vec<String>>,
    pub(super) budget_chars: usize,
    pub(super) expected: Vec<HydratedUnit>,
    pub(super) withheld: usize,
}

#[derive(Deserialize)]
pub(super) struct Verbs {
    pub(super) chain_walk: Vec<ChainWalkCase>,
    pub(super) bound_rows: Vec<BoundCase>,
    pub(super) tunnels_among: Vec<AmongCase>,
    pub(super) query: String,
    pub(super) span_query_vector: Vec<f32>,
    pub(super) span_scores: SpanScoresCase,
    pub(super) score_units: Vec<VerbScoreCase>,
    pub(super) apply_revisions: Vec<RevisionVerbCase>,
    pub(super) hydrate: HydrateCase,
}

#[derive(Deserialize)]
pub(super) struct Fixture {
    pub(super) base_time: i64,
    pub(super) model_id: String,
    pub(super) model_version: String,
    pub(super) dim: i64,
    pub(super) drawers: Vec<DrawerSpec>,
    pub(super) tunnels: Vec<TunnelSpec>,
    pub(super) facts: Vec<FactSpec>,
    pub(super) verbs: Verbs,
}

impl Fixture {
    pub(super) fn drawer(&self, key: &str) -> &DrawerSpec {
        self.drawers.iter().find(|d| d.key == key).unwrap_or_else(|| panic!("no drawer {key}"))
    }
    pub(super) fn id(&self, key: &str) -> String {
        self.drawers.iter().find(|d| d.key == key).map(|d| d.id.clone()).unwrap_or_else(|| key.to_string())
    }
    pub(super) fn ids(&self, keys: &[String]) -> Vec<String> {
        keys.iter().map(|k| self.id(k)).collect()
    }
    pub(super) fn key(&self, id: &str) -> String {
        self.drawers
            .iter()
            .find(|d| d.id.eq_ignore_ascii_case(id))
            .map(|d| d.key.clone())
            .unwrap_or_else(|| id.to_string())
    }
    /// The fixture instant `offset` seconds after `base_time` (epoch seconds), in
    /// epoch milliseconds: the unit of the estate's clocks and drawer times.
    pub(super) fn time(&self, offset: i64) -> i64 {
        (self.base_time + offset) * 1000
    }
    pub(super) fn unit(&self, keys: &[String]) -> ComposedUnit {
        ComposedUnit::new(
            keys.iter()
                .map(|k| {
                    let d = self.drawer(k);
                    // ComposedRow.event_time is epoch seconds.
                    ComposedRow { id: d.id.clone(), event_time: self.base_time + d.offset, wing: d.wing.clone(), room: d.room.clone() }
                })
                .collect(),
        )
    }
}

pub(super) fn load() -> Fixture {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../Tests/Conformance/composed_recall_vectors.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("read fixture")).expect("fixture JSON must parse")
}
