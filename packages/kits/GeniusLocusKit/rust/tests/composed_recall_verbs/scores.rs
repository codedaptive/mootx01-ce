// codechi:test zit
//! The score verbs: span_scores and the BM25, span and fact score columns,
//! present or absent with their sources.

use std::collections::BTreeMap;

use genius_locus_kit::composed_recall_operators::{ComposedUnit, ScoreAggregate, ScoreSignal};

use super::fixture::load;
use super::support::{open, seed};

#[test]
// slow: seed captures fixture content through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn span_scores_best_span_cosine_per_id() {
    let s = seed(false, true);
    let c = &s.fixture.verbs.span_scores;
    let out = s
        .coord
        .span_scores(&s.handle, &s.fixture.ids(&c.ids), &s.fixture.verbs.query)
        .expect("span_scores")
        .expect("span column present");
    let observed: BTreeMap<String, f64> = out.into_iter().map(|(id, v)| (s.fixture.key(&id), v)).collect();
    assert_eq!(observed, c.expected);
}

#[test]
// slow: seed captures fixture content through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn score_verbs_bm25_span_fact_columns() {
    let s = seed(true, true);
    let query = s.fixture.verbs.query.clone();
    for (index, c) in s.fixture.verbs.score_units.iter().enumerate() {
        let units: Vec<ComposedUnit> = c.units.iter().map(|u| s.fixture.unit(u)).collect();
        let scored = match c.signal {
            ScoreSignal::Bm25 => s.coord.score_units_bm25(&s.handle, &units, &query, c.aggregate).expect("bm25"),
            ScoreSignal::Span => s.coord.score_units_span(&s.handle, &units, &query, c.aggregate).expect("span"),
            ScoreSignal::Fact => Some(
                s.coord
                    .score_units_fact_at(&s.handle, &units, &query, c.aggregate, s.fixture.time(0))
                    .expect("fact"),
            ),
        }
        .unwrap_or_else(|| panic!("case {index}: column present"));
        let observed: Vec<f64> =
            scored.iter().map(|u| u.scores.get(c.signal.name()).copied().unwrap_or(f64::NAN)).collect();
        assert_eq!(observed, c.expected, "case {index} {:?} {:?}", c.signal, c.aggregate);
        let members: Vec<_> = scored.iter().map(|u| u.members.clone()).collect();
        let expected_members: Vec<_> = units.iter().map(|u| u.members.clone()).collect();
        assert_eq!(members, expected_members, "case {index}: units unchanged");
    }
}

#[test]
fn score_verbs_absent_sources_leave_the_column_absent() {
    let fixture = load();
    // Missing registrations return before any fixture row is read.
    let (coord, handle, _) = open(fixture.time(0));
    let units: Vec<ComposedUnit> = fixture.verbs.score_units[0].units.iter().map(|u| fixture.unit(u)).collect();
    assert_eq!(coord.score_units_bm25(&handle, &units, "trail running", ScoreAggregate::Max).unwrap(), None);
    assert_eq!(coord.score_units_span(&handle, &units, "trail running", ScoreAggregate::Max).unwrap(), None);
    assert_eq!(coord.span_scores(&handle, &[fixture.id("a-s1-1")], "trail running").unwrap(), None);
}
