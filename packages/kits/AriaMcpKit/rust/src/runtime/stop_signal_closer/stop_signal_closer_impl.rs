//! `impl StopSignalCloser`: a new open signal with its closer, and `close`.

use super::super::StopSignal;
use super::StopSignalCloser;

impl StopSignalCloser {
    /// A new open signal and the closer that alone can close it. Clone the
    /// signal as often as needed; every clone sees the close.
    pub fn new() -> (StopSignalCloser, StopSignal) {
        let signal = StopSignal::open();
        (StopSignalCloser { signal: signal.clone() }, signal)
    }

    /// Close the signal now and wake every waiter.
    pub fn close(self) {
        self.signal.close();
    }
}
