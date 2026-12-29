use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, SpanEncoder};

use crate::span_encoder_lane_support::ScriptedSpanEncoder;

pub(super) struct BlockingSpanEncoder {
    inner: ScriptedSpanEncoder,
    calls: Arc<AtomicUsize>,
    block: Mutex<Option<(Sender<()>, Receiver<()>)>>,
}

impl BlockingSpanEncoder {
    pub(super) fn new(
        calls: Arc<AtomicUsize>,
        block: Option<(Sender<()>, Receiver<()>)>,
    ) -> Self {
        Self { inner: ScriptedSpanEncoder::live(), calls, block: Mutex::new(block) }
    }
}

impl SpanEncoder for BlockingSpanEncoder {
    fn spec(&self) -> &EncoderModelSpec {
        self.inner.spec()
    }

    fn encode_query(&self, text: &str) -> Result<Vec<f32>, EncoderError> {
        self.inner.encode_query(text)
    }

    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if let Some((entered, release)) = self.block.lock().unwrap().take() {
            entered.send(()).unwrap();
            release.recv().unwrap();
        }
        self.inner.encode_spans(spans)
    }
}
