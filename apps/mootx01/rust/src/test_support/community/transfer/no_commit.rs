//! `no_commit`: asserts the estate received no import and no export.

use super::estate_call::EstateCall;
use super::scratch::Scratch;

pub fn no_commit(s: &Scratch) {
    assert!(!s.calls().iter().any(|c| matches!(c, EstateCall::Import(..) | EstateCall::Export(..))));
}
