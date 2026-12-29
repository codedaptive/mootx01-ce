// codechi:test rit
//! apply_revisions and hydrate_units over the fixture estate.

use genius_locus_kit::composed_recall_operators::ComposedUnit;
use locus_kit::filter::RecallFrame;

use super::support::seed;

#[test]
// slow: seed captures fixture content through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn apply_revisions_supersedes_tunnel_and_superseded_lineage() {
    let s = seed(false, false);
    for c in &s.fixture.verbs.apply_revisions {
        let units: Vec<ComposedUnit> = c.units.iter().map(|u| s.fixture.unit(u)).collect();
        let out = s.coord.apply_revisions(&s.handle, &units).expect("apply_revisions");
        let got: Vec<Option<usize>> = out.iter().map(|u| u.replaced_by).collect();
        assert_eq!(got, c.expected);
    }
}

#[test]
// slow: seed captures fixture content through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn hydrate_units_bodies_budget_cut_and_withheld() {
    let s = seed(false, false);
    let c = &s.fixture.verbs.hydrate;
    let units: Vec<ComposedUnit> = c.units.iter().map(|u| s.fixture.unit(u)).collect();
    let mut frame = RecallFrame::new(vec![]);
    frame.limit = Some(1);
    let out = s.coord.hydrate_units(&s.handle, &units, &frame, c.budget_chars).expect("hydrate_units");
    assert_eq!(out.withheld, c.withheld);
    let got_units: Vec<ComposedUnit> = out.units.iter().map(|u| u.unit.clone()).collect();
    assert_eq!(got_units, units);
    for (body, expected) in out.units.iter().zip(&c.expected) {
        let keys: Vec<String> = body.bodies.iter().map(|b| s.fixture.key(&b.id)).collect();
        assert_eq!(keys, expected.bodies);
        assert_eq!(body.cut_member_id.as_deref().map(|id| s.fixture.key(id)), expected.cut);
        for b in &body.bodies {
            assert_eq!(b.content, s.fixture.drawer(&s.fixture.key(&b.id)).content);
        }
    }
    assert_eq!(out.units.len(), c.expected.len());
}
