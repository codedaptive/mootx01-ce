use std::thread;

use corpus_kit::encoder::EncoderError;

pub(super) fn spawn(name: &str, step: &str, body: impl FnOnce() + Send + 'static) -> Result<(), EncoderError> {
    thread::Builder::new()
        .name("onnx-call".into())
        .spawn(body)
        .map(drop)
        .map_err(|error| EncoderError::InferenceFailed(format!("{name}: {step}: {error}")))
}
