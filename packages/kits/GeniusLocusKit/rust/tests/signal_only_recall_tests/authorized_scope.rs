// codechi:test rit
use locus_kit::filter::Filter;
use super::support::{request, seed, NOW};

#[test]
fn authorized_scope_precedes_top_k() {
    let seed = seed(true);
    // Private owns the estate-wide rank one. Authorization must narrow the
    // ranking universe before a one-candidate budget is applied.
    let mut scoped = request(&seed);
    scoped.budget = Some(1);
    let result = seed.coord.query_signal(&seed.handle, scoped, NOW + 1).unwrap();
    assert_eq!(result.items.iter().map(|x| &x.id).collect::<Vec<_>>(), vec![&seed.ids[&seed.fixture.expected.dense_first]]);
    assert!(!result.items.iter().any(|x| x.id == seed.ids["out-of-scope"]));
    let mut absent = request(&seed);
    absent.filter = Filter::All(vec![Filter::Unconfirmed, Filter::InWing("no-such-authorized-wing".into())]);
    assert!(seed.coord.query_signal(&seed.handle, absent, NOW + 1).unwrap().items.is_empty());
}
