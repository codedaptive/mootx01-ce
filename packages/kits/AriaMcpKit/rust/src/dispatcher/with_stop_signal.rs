//! `Dispatcher::with_stop_signal`: the signal the serve closes when its open
//! lane stops.

use crate::runtime::StopSignal;

use super::Dispatcher;

impl Dispatcher {
    /// Builder-style injection of the stop signal `stop_signal` returns; it
    /// closes when that signal's `StopSignalCloser` does. The runtime's
    /// hand-off (`run_mounted_with`) sets one on the dispatcher it builds and
    /// closes it when the open lane stops.
    pub fn with_stop_signal(mut self, signal: StopSignal) -> Self {
        self.stop_signal = signal;
        self
    }
}
