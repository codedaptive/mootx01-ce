
use std::sync::{Arc, Mutex};
use std::thread;

use corpus_kit_providers::deadline_test_seams::{wait_for_move, FallBackWatch, Moving};
use crate::deadline_contract::Latch;

/// A state holding the watch, as the set's `GraphState` does.
#[derive(Default)]
struct State(FallBackWatch);

impl AsMut<FallBackWatch> for State {
    fn as_mut(&mut self) -> &mut FallBackWatch { &mut self.0 }
}

#[test]
fn deadline_contract_fall_back_end_wakes_waiter() {
    let state = Arc::new(Mutex::new(State::default()));
    state.lock().unwrap().0.begin();
    let woken = state.lock().unwrap().0.watch();
    let entered = Arc::new(Latch::default());
    let (shared, opened) = (Arc::clone(&state), Arc::clone(&entered));
    let ender = thread::spawn(move || {
        opened.wait();
        shared.lock().unwrap().0.end();
    });
    entered.open();
    wait_for_move(woken);
    assert!(!state.lock().unwrap().0.moving());
    ender.join().unwrap();
}

#[test]
fn deadline_contract_panicking_fall_back_ends_on_drop() {
    let state = Arc::new(Mutex::new(State::default()));
    state.lock().unwrap().0.begin();
    let (built, go) = (Arc::new(Latch::default()), Arc::new(Latch::default()));
    let (shared, built_a, go_a) = (Arc::clone(&state), Arc::clone(&built), Arc::clone(&go));
    let walk = thread::spawn(move || {
        let _moving = Moving::new(&*shared);
        built_a.open();
        go_a.wait();
        panic!("the fall-back walk panicked");
    });
    built.wait();
    let woken = state.lock().unwrap().0.watch();
    let entered = Arc::new(Latch::default());
    let (go_b, opened) = (Arc::clone(&go), Arc::clone(&entered));
    let opener = thread::spawn(move || {
        opened.wait();
        go_b.open();
    });
    entered.open();
    wait_for_move(woken);
    assert!(!state.lock().unwrap().0.moving());
    assert!(walk.join().is_err());
    opener.join().unwrap();
}
