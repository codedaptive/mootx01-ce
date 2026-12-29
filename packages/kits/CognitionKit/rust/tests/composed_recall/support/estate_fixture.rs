use std::path::PathBuf;

use locus_kit::tunnel_operational::TunnelKind;
use serde::Deserialize;

// MARK: - The GLK Part 2 fixture (the parts the estate is built from)

#[derive(Deserialize, Clone)]
pub(crate) struct Row {
    pub(crate) index: u32,
    pub(crate) int8: Vec<i8>,
    pub(crate) scale: f32,
}

#[derive(Deserialize, Clone)]
pub(crate) struct DrawerSpec {
    pub(crate) key: String,
    pub(crate) id: String,
    pub(crate) wing: String,
    pub(crate) room: String,
    pub(crate) offset: i64,
    pub(crate) content: String,
    pub(crate) state: String,
    pub(crate) lineage_of: Option<String>,
    pub(crate) sensitivity: String,
    pub(crate) span_indexed: bool,
    pub(crate) rows: Vec<Row>,
}

#[derive(Deserialize)]
pub(crate) struct TunnelSpec {
    pub(crate) id: String,
    pub(crate) kind: String,
    pub(crate) source: String,
    pub(crate) target: String,
    pub(crate) offset: i64,
    pub(crate) tombstoned: bool,
}

#[derive(Deserialize)]
pub(crate) struct FactSpec {
    pub(crate) id: String,
    pub(crate) subject: String,
    pub(crate) predicate: String,
    pub(crate) object: String,
    pub(crate) search_projection: String,
    pub(crate) rows: Vec<Row>,
}

#[derive(Deserialize)]
pub(crate) struct Verbs {
    pub(crate) span_query_vector: Vec<f32>,
}

#[derive(Deserialize)]
pub(crate) struct EstateFixture {
    pub(crate) base_time: i64,
    pub(crate) model_id: String,
    pub(crate) model_version: String,
    pub(crate) dim: i64,
    pub(crate) drawers: Vec<DrawerSpec>,
    pub(crate) tunnels: Vec<TunnelSpec>,
    pub(crate) facts: Vec<FactSpec>,
    pub(crate) verbs: Verbs,
}

impl EstateFixture {
    pub(crate) fn load() -> Self {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../GeniusLocusKit/Tests/Conformance/composed_recall_vectors.json");
        serde_json::from_str(&std::fs::read_to_string(path).expect("read GLK fixture")).expect("GLK fixture parses")
    }
    pub(crate) fn drawer(&self, key: &str) -> &DrawerSpec {
        self.drawers.iter().find(|d| d.key == key).unwrap_or_else(|| panic!("no drawer {key}"))
    }
    pub(crate) fn id(&self, key: &str) -> String {
        self.drawers.iter().find(|d| d.key == key).map(|d| d.id.clone()).unwrap_or_else(|| key.to_string())
    }
    pub(crate) fn key(&self, id: &str) -> String {
        self.drawers
            .iter()
            .find(|d| d.id.eq_ignore_ascii_case(id))
            .map(|d| d.key.clone())
            .unwrap_or_else(|| id.to_string())
    }
    /// The fixture instant `offset` seconds after the base, in epoch seconds:
    /// the unit of `ComposedRecallRequest.as_of`.
    pub(crate) fn time(&self, offset: i64) -> i64 {
        self.base_time + offset
    }
    /// The fixture instant `offset` seconds after the base, in epoch
    /// milliseconds: the unit LocusKit stores in `Drawer.event_time` and
    /// `filed_at` and in tunnel times, and the unit of the recall `now`.
    pub(crate) fn time_ms(&self, offset: i64) -> i64 {
        (self.base_time + offset) * 1_000
    }
}

pub(crate) fn kind(name: &str) -> TunnelKind {
    match name {
        "parent" => TunnelKind::Parent,
        "respondsTo" => TunnelKind::RespondsTo,
        "supersedes" => TunnelKind::Supersedes,
        "references" => TunnelKind::References,
        other => panic!("unknown tunnel kind {other}"),
    }
}
