use std::io::Write;
use std::sync::{Arc, Mutex, PoisonError};

use serving_lib::{FrameSink, Logger};

pub(super) struct WriterFrameSink<W: Write + Send> {
    out: Mutex<W>,
    logger: Arc<dyn Logger>,
}

impl<W: Write + Send> WriterFrameSink<W> {
    pub(super) fn new(out: W, logger: Arc<dyn Logger>) -> Self {
        WriterFrameSink { out: Mutex::new(out), logger }
    }
}

impl<W: Write + Send> FrameSink for WriterFrameSink<W> {
    fn write_frame(&self, frame: &[u8]) {
        let mut out = self.out.lock().unwrap_or_else(PoisonError::into_inner);
        if out.write_all(frame).and_then(|()| out.write_all(b"\n")).is_err() {
            self.logger.log("mootx01 proxy: stdout write failed (client hung up)");
            return;
        }
        let _ = out.flush();
    }
}
