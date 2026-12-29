// codechi:test rit
use std::collections::BTreeMap;

use cognition_kit::composed_recall::{run_composed_recall, ComposedRecallRequest};
use cognition_kit::error::{RecipeError, RecipeRunError};
use locus_kit::filter::Filter;

use super::support::{cases, filter, shared_seed, Trace};

#[test]
fn every_shared_case_units_revisions_bodies_cuts_score_columns_trace() {
    for c in cases().cases {
        let seeded = shared_seed();
        let s = seeded.get(c.span);
        let request = ComposedRecallRequest {
            config: c.config.clone(),
            filter: filter(&c.filter, &s.fixture),
            as_of: c.as_of.map(|offset| s.fixture.time(offset)),
        };
        let result = run_composed_recall(&s.coord, &s.handle, &request, s.fixture.time_ms(0)).expect(&c.name);
        let units: Vec<Vec<String>> =
            result.units.iter().map(|u| u.unit.members.iter().map(|m| s.fixture.key(&m.id)).collect()).collect();
        assert_eq!(units, c.expected.units, "{}: units", c.name);
        let replaced: Vec<Option<usize>> = result.units.iter().map(|u| u.unit.replaced_by).collect();
        assert_eq!(replaced, c.expected.replaced_by, "{}: replaced_by", c.name);
        let bodies: Vec<Vec<String>> =
            result.units.iter().map(|u| u.bodies.iter().map(|b| s.fixture.key(&b.id)).collect()).collect();
        assert_eq!(bodies, c.expected.bodies, "{}: bodies", c.name);
        let cut: Vec<Option<String>> =
            result.units.iter().map(|u| u.cut_member_id.as_ref().map(|id| s.fixture.key(id))).collect();
        assert_eq!(cut, c.expected.cut, "{}: cut", c.name);
        let scores: Vec<BTreeMap<String, f64>> = result.units.iter().map(|u| u.unit.scores.clone()).collect();
        assert_eq!(scores, c.expected.scores, "{}: scores", c.name);
        assert_eq!(result.absent_signals, c.expected.absent, "{}: absent", c.name);
        assert_eq!(result.withheld, c.expected.withheld, "{}: withheld", c.name);
        let trace = Trace {
            gathered: result.trace.gathered,
            bounded: result.trace.bounded,
            units: result.trace.units,
            after_threshold: result.trace.after_threshold,
            picked: result.trace.picked,
        };
        assert_eq!(trace, c.expected.trace, "{}: trace", c.name);
        for body in result.units.iter().flat_map(|u| u.bodies.iter()) {
            assert_eq!(body.content, s.fixture.drawer(&s.fixture.key(&body.id)).content, "{}: body", c.name);
        }
        // Every returned member is the anchor person's unless the case
        // gathers both profiles.
        if !c.name.starts_with("union") {
            assert!(result.units.iter().all(|u| u.unit.members.iter().all(|m| m.wing == "alice")), "{}", c.name);
        }
    }
}

#[test]
fn refused_configurations_name_the_parameter_and_the_reason() {
    let shared = cases();
    let seeded = shared_seed();
    let s = seeded.get(true);
    for r in &shared.refusals {
        let request = ComposedRecallRequest {
            config: r.config.clone(),
            filter: Filter::CurrentlyBelieve,
            as_of: r.as_of.map(|offset| s.fixture.time(offset)),
        };
        let error = run_composed_recall(&s.coord, &s.handle, &request, s.fixture.time_ms(0)).expect_err(&r.name);
        assert_eq!(
            error,
            RecipeRunError::Recipe(RecipeError::InvalidConfiguration { parameter: r.parameter.clone(), reason: r.reason.clone() }),
            "{}",
            r.name
        );
    }
    drop(seeded);
    let seeded = shared_seed();
    let unregistered = seeded.get(false);
    let r = &shared.absent_refusal;
    let request = ComposedRecallRequest { config: r.config.clone(), filter: Filter::CurrentlyBelieve, as_of: None };
    let error = run_composed_recall(&unregistered.coord, &unregistered.handle, &request, unregistered.fixture.time_ms(0))
        .expect_err(&r.name);
    assert_eq!(
        error,
        RecipeRunError::Recipe(RecipeError::InvalidConfiguration { parameter: r.parameter.clone(), reason: r.reason.clone() }),
        "{}",
        r.name
    );
}
