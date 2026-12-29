use super::{HostState, ModelHostError, Settled};

/// The settle step of a load that stored its own value: the outcome as it is.
pub(super) fn kept<T>(_: &mut HostState, _: u64, outcome: Result<T, ModelHostError>) -> Settled<T> {
    Settled { outcome, orphan: None }
}
