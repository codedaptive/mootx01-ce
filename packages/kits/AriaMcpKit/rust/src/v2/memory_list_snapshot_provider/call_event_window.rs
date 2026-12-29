//! `CallEventWindow`: the provider's view of the call's event window.

/// The provider's view of the call window: `(start, end)` inclusive
/// epoch-millisecond bounds, either open; the error names the argument.
pub type CallEventWindow = fn() -> Result<Option<(Option<i64>, Option<i64>)>, (&'static str, String)>;
