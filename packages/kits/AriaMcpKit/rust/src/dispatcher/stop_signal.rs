//! `Dispatcher::stop_signal`: a clone of the dispatcher's stop signal.

use crate::runtime::StopSignal;

use super::Dispatcher;

impl Dispatcher {
    /// A clone of this dispatcher's stop signal. It closes when the closer of
    /// the signal given to `with_stop_signal` closes; for the dispatcher
    /// `runtime::run_mounted_with` builds and hands its hook, that is when the
    /// open lane stops. A dispatcher given no signal (`Dispatcher::new` with no
    /// `with_stop_signal`) has a signal that never closes.
    pub fn stop_signal(&self) -> StopSignal {
        self.stop_signal.clone()
    }
}
