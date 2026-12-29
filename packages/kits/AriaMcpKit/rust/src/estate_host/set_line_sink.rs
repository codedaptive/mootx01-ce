use std::sync::Arc;

use super::EstateHost;

impl EstateHost {
    pub fn set_line_sink(&mut self, sink: Arc<dyn Fn(&str) + Send + Sync>) {
        self.line_sink = Some(sink);
    }
}
