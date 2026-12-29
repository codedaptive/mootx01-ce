use super::state::State;

/// Resets the call state on entry and restores the previous value on drop,
/// so a nested dispatch never inherits an outer call's window.
pub(crate) struct CallGuard(pub(super) State);
