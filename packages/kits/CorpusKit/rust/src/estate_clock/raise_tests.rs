// codechi:test rit
// raise_tests.rs: the chunk-clock raise tests, per clock state and across the seed install.

use super::test_support::clock;
use super::*;

/// C1 raise, per clock state: unseeded stays unseeded and remembers the floor (applied at
/// seed time, `raise_while_unseeded_applies_when_the_seed_installs`); pending takes the
/// greater seed; ready moves the generator up; a floor below the clock changes nothing.
#[test]
fn raise_lifts_the_chunk_clock_and_never_lowers_it() {
    let unseeded = clock();
    unseeded.raise_chunks(HLC::new(5000, 2, 9)).unwrap();
    let state = unseeded.chunk.lock().unwrap();
    assert!(state.seed.is_none(), "unseeded: a raise reads no storage seed");
    assert_eq!(state.pending_floor, Some((5000, 2)), "unseeded: the floor is remembered");
    drop(state);

    let empty = clock();
    empty.install_seed(None).unwrap();
    empty.raise_chunks(HLC::new(5000, 2, 9)).unwrap();
    assert_eq!(empty.chunk_stamp(1000).unwrap(), HLC::new(5000, 3, 1), "pending empty estate");

    let pending = clock();
    pending.install_seed(Some(HLC::new(7000, 0, 1))).unwrap();
    pending.raise_chunks(HLC::new(5000, 2, 9)).unwrap();
    assert_eq!(pending.chunk_stamp(1000).unwrap(), HLC::new(7000, 1, 1), "pending: a lower floor keeps the seed");

    let ready = clock();
    ready.install_seed(None).unwrap();
    assert_eq!(ready.chunk_stamp(1000).unwrap(), HLC::new(1000, 0, 1));
    ready.raise_chunks(HLC::new(5000, 2, 9)).unwrap();
    assert_eq!(ready.chunk_stamp(1000).unwrap(), HLC::new(5000, 3, 1), "ready: raised to the floor");
    ready.raise_chunks(HLC::new(10, 0, 1)).unwrap();
    assert_eq!(ready.chunk_stamp(1000).unwrap(), HLC::new(5000, 4, 1), "ready: a lower floor changes nothing");
    // A floor whose logical count is past the packed field: the next stamp carries.
    ready.raise_chunks(HLC::new(5000, 70_000, 1)).unwrap();
    assert_eq!(ready.chunk_stamp(1000).unwrap(), HLC::new(5001, 0, 1));
}

/// § 10 R7: a raise while unseeded is remembered; the seed that installs later is the greater
/// of the persisted seed and the floor, so the first stamp comes after the floor. A floor
/// below the persisted seed changes nothing, and a later lower raise never lowers it.
#[test]
fn raise_while_unseeded_applies_when_the_seed_installs() {
    let below = clock();
    below.raise_chunks(HLC::new(5000, 2, 9)).unwrap();
    below.raise_chunks(HLC::new(10, 0, 1)).unwrap();
    below.install_seed(Some(HLC::new(3000, 0, 1))).unwrap();
    assert_eq!(below.chunk_stamp(1000).unwrap(), HLC::new(5000, 3, 1), "seed below the floor: the floor wins");

    let empty = clock();
    empty.raise_chunks(HLC::new(5000, 2, 9)).unwrap();
    empty.install_seed(None).unwrap();
    assert_eq!(empty.chunk_stamp(1000).unwrap(), HLC::new(5000, 3, 1), "empty estate: the floor is the seed");

    let above = clock();
    above.raise_chunks(HLC::new(5000, 2, 9)).unwrap();
    above.install_seed(Some(HLC::new(7000, 0, 1))).unwrap();
    assert_eq!(above.chunk_stamp(1000).unwrap(), HLC::new(7000, 1, 1), "seed above the floor: the seed wins");
}
