// codechi:test zit
use std::sync::Mutex;

use crate::fall_back_moving::Moving;
use super::FallBackWatch;

/// A state holding the watch, as the set's `GraphState` does.
#[derive(Default)]
struct State(FallBackWatch);

impl AsMut<FallBackWatch> for State {
    fn as_mut(&mut self) -> &mut FallBackWatch { &mut self.0 }
}

#[test]
fn deadline_contract_ended_guard_clears_nothing_later() {
    let state = Mutex::new(State::default());
    state.lock().unwrap().0.begin();
    let first = Moving::new(&state);
    {
        let mut locked = state.lock().unwrap();
        first.end(&mut locked);
        locked.0.begin();
    }
    assert!(state.lock().unwrap().0.moving());
}
