// impl Default for QueueLatencyWindow: a 100-sample window.

use super::QueueLatencyWindow;

impl Default for QueueLatencyWindow {
    fn default() -> Self {
        QueueLatencyWindow::new(100)
    }
}
