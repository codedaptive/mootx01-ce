use crate::ep_ready_state::EpReadyState;

const E_UNEXPECTED: i32 = 0x8000FFFFu32 as i32;

pub(crate) fn ready_state_from_raw(hresult: i32, state: i32) -> Result<EpReadyState, i32> {
    if hresult < 0 {
        return Err(hresult);
    }
    match state {
        0 => Ok(EpReadyState::Ready),
        1 => Ok(EpReadyState::NotReady),
        2 => Ok(EpReadyState::NotPresent),
        _ => Err(E_UNEXPECTED),
    }
}

#[cfg(test)]
#[path = "ready_state_from_raw_tests.rs"]
mod tests;
