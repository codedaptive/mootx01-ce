// Shared setup for the fact-read golden pins: the fixture clock, the fixture
// JSON shapes, the normalised observed row, the loader and the exact check.

use std::path::PathBuf;

use serde::Deserialize;

use super::run::run;

/// The fixture's one instant, epoch milliseconds: the Swift twin's
/// `Date(timeIntervalSince1970: 1_790_000_000)` (FactVectorReadsCrossPortFixtureTests).
pub(super) const NOW: i64 = 1_790_000_000_000;

#[derive(Deserialize)]
pub(super) struct Row {
    pub(super) index: u32,
    pub(super) int8: Vec<i8>,
    pub(super) scale: f32,
}

#[derive(Deserialize)]
pub(super) struct FactSpec {
    pub(super) id: String,
    pub(super) subject: String,
    pub(super) predicate: String,
    pub(super) object: String,
    pub(super) search_projection: String,
    pub(super) source_drawer: String,
    pub(super) retired: bool,
    pub(super) rows: Vec<Row>,
}

#[derive(Deserialize)]
pub(super) struct DrawerSpec {
    pub(super) key: String,
    pub(super) content: String,
    pub(super) sensitivity: String,
    pub(super) span_indexed: bool,
    pub(super) rows: Vec<Row>,
}

#[derive(Deserialize)]
pub(super) struct Probe {
    pub(super) vector: Option<Vec<f32>>,
    pub(super) text: Option<String>,
    pub(super) fact_id: Option<String>,
    pub(super) drawer: Option<String>,
}

#[derive(Deserialize)]
struct Expected {
    id: String,
    score: Option<f64>,
    half: Option<String>,
    span_index: Option<u32>,
    source_drawer: String,
}

#[derive(Deserialize)]
pub(super) struct Fixture {
    pub(super) read: String,
    pub(super) model_id: String,
    pub(super) model_version: String,
    pub(super) dim: i64,
    pub(super) facts: Vec<FactSpec>,
    pub(super) drawers: Vec<DrawerSpec>,
    pub(super) probe: Probe,
    pub(super) limit: usize,
    expected: Vec<Expected>,
}

/// One observed result row, normalised across the three match types so the
/// comparison is one loop. `id` is a fact id, or a drawer KEY. A vector read
/// carries its f32 score widened to f64, exactly as the Swift twin does.
#[derive(Debug, PartialEq)]
pub(super) struct Observed {
    pub(super) id: String,
    pub(super) score: f64,
    pub(super) half: Option<String>,
    pub(super) span_index: Option<u32>,
    pub(super) source_drawer: String,
}

fn load(name: &str) -> Fixture {
    // CARGO_MANIFEST_DIR is GeniusLocusKit/rust/; the fixtures are shared
    // with the Swift twin under Tests/Conformance/.
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../Tests/Conformance").join(name);
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    serde_json::from_str::<Fixture>(&raw).expect("fixture JSON must parse")
}

/// Compare exactly. A vector read's score is an f32; the fixture holds it as
/// a JSON number that round-trips to that f32. A null expected score is
/// never accepted (NaN compares unequal to every observed score).
pub(super) fn check(name: &str) {
    check_as(name, None);
}

/// `check` with the fixture's read replaced by `read` when given.
pub(super) fn check_as(name: &str, read: Option<&str>) {
    let mut fixture = load(name);
    if let Some(read) = read {
        fixture.read = read.to_string();
    }
    let observed = run(&fixture);
    let is_float_read = fixture.read != "facts_matching_text";
    let expected: Vec<Observed> = fixture
        .expected
        .iter()
        .map(|e| Observed {
            id: e.id.clone(),
            score: e.score.map(|s| if is_float_read { f64::from(s as f32) } else { s }).unwrap_or(f64::NAN),
            half: e.half.clone(),
            span_index: e.span_index,
            source_drawer: e.source_drawer.clone(),
        })
        .collect();
    assert_eq!(observed, expected, "{name}");
}
