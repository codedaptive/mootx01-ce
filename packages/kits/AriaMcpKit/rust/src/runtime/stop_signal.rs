//! The signal a serve hands its host to say the open lane has stopped. Its
//! impl is in `stop_signal/stop_signal_impl.rs`, a child module so the state
//! stays private; only a `StopSignalCloser` closes it.

mod stop_signal_impl;

use std::sync::{Arc, Condvar, Mutex};

/// A one-way stop flag shared by every clone: open until its
/// `StopSignalCloser` closes or drops, then stopped for good.
///
/// A host keeps a clone (`Dispatcher::stop_signal`) and waits on it to learn
/// that the serve's open lane (stdio or loopback HTTP) has stopped, so it can
/// stop the work it hung on that dispatcher.
#[derive(Clone)]
pub struct StopSignal {
    /// `true` once closed; the condvar wakes every waiter at that moment.
    state: Arc<(Mutex<bool>, Condvar)>,
}
