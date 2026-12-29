/// Records every daemon-control call in order; the recorder IS the
/// daemon, so no service manager is ever reached from a test.
pub(crate) struct RecordingDaemon {
    running: bool,
    stop_succeeds: bool,
    calls: std::cell::RefCell<Vec<&'static str>>,
}

impl RecordingDaemon {
    pub(crate) fn new(running: bool, stop_succeeds: bool) -> Self {
        Self { running, stop_succeeds, calls: std::cell::RefCell::new(Vec::new()) }
    }
    pub(crate) fn calls(&self) -> Vec<&'static str> {
        self.calls.borrow().clone()
    }
}

impl super::DaemonControl for RecordingDaemon {
    fn is_running(&self) -> bool {
        self.calls.borrow_mut().push("is_running");
        self.running
    }
    fn stop(&self) -> bool {
        self.calls.borrow_mut().push("stop");
        self.stop_succeeds
    }
    fn start(&self) -> bool {
        self.calls.borrow_mut().push("start");
        true
    }
}
