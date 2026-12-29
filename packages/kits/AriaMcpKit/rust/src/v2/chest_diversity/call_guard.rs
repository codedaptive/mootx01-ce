/// Resets the call state on entry and restores the previous value on drop,
/// so a nested dispatch never inherits an outer call's modifier.
pub(crate) struct CallGuard(pub(super) Option<bool>);
