//! Records this call's withheld count when the call asked for it.
use super::call_state::CALL;

pub(crate) fn record(count: usize) {
    CALL.with(|s| { let mut s = s.borrow_mut(); if s.enabled { s.count = Some(count); } });
}
