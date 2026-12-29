//! The one owner that closes a `StopSignal`. Its constructor and `close` are
//! in `stop_signal_closer/stop_signal_closer_impl.rs`, its `Drop` in
//! `stop_signal_closer/stop_signal_closer_drop.rs`.

mod stop_signal_closer_drop;
mod stop_signal_closer_impl;

use super::StopSignal;

/// Closes its `StopSignal` when `close` is called or when it drops, whichever
/// comes first, so a serve that unwinds still tells its host it stopped.
pub struct StopSignalCloser {
    signal: StopSignal,
}
