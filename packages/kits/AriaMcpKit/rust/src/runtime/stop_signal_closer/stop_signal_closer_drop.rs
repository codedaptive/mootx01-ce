//! `Drop for StopSignalCloser`: a dropped closer closes its signal.

use super::StopSignalCloser;

impl Drop for StopSignalCloser {
    fn drop(&mut self) {
        self.signal.close();
    }
}
