// codechi:test zit
use super::ready_state_from_raw;
use crate::ep_ready_state::EpReadyState;

#[test]
fn ready_state_from_raw_maps_the_three_states_and_fails_on_a_failure_or_unknown_state() {
    let rows = [
        (0, 0, Ok(EpReadyState::Ready)),
        (0, 1, Ok(EpReadyState::NotReady)),
        (0, 2, Ok(EpReadyState::NotPresent)),
        (1, 0, Ok(EpReadyState::Ready)),
        (0, 3, Err(-2147418113)),
        (0, -1, Err(-2147418113)),
        (0, i32::MAX, Err(-2147418113)),
        (-2147467259, 0, Err(-2147467259)),
        (-2147024894, 3, Err(-2147024894)),
    ];
    for (hresult, state, expected) in rows {
        assert_eq!(ready_state_from_raw(hresult, state), expected, "hresult {hresult}, state {state}");
    }
}
