// codechi:test zit
use genius_locus_kit::signal_read::SignalReadError;
use super::support::{request, seed, NOW};

#[test]
fn query_signal_rejects_int_max_limit() {
    let seed = seed(false);
    let mut req = request(&seed);
    req.limit = usize::MAX;
    assert_eq!(seed.coord.query_signal(&seed.handle, req, NOW).unwrap_err(),
        SignalReadError::InvalidLimit(usize::MAX));
}

#[test]
fn query_signal_rejects_int_max_budget() {
    let seed = seed(false);
    let mut req = request(&seed);
    req.budget = Some(usize::MAX);
    assert_eq!(seed.coord.query_signal(&seed.handle, req, NOW).unwrap_err(),
        SignalReadError::InvalidBudget(usize::MAX));
}
