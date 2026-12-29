//! `OnnxGraphSet::run`.

use corpus_kit::encoder::EncoderError;

use crate::shape_ladder::InferenceShape;

use super::OnnxGraphSet;

impl OnnxGraphSet {
    /// Run the graph for `shape` on `inputs` and hand the outputs to `read`.
    pub fn run<T: Send + 'static>(
        &self,
        shape: InferenceShape,
        inputs: Vec<(std::borrow::Cow<'static, str>, ort::session::SessionInputValue<'static>)>,
        read: impl FnOnce(&ort::session::SessionOutputs<'_>) -> Result<T, EncoderError> + Send + 'static,
    ) -> Result<T, EncoderError> {
        if !self.ladder.shapes().contains(&shape) {
            return Err(EncoderError::InferenceFailed(format!("{}: the asset has no {shape} graph", self.maker.artifact())));
        }
        if let Some(reason) = self.gate.dead_reason() {
            return Err(EncoderError::ModelDead(reason));
        }
        self.reattempt_engine();
        let session = self.session(shape)?;
        let model = self.gate.model().to_string();
        self.gate.run("prediction", move || {
            let mut session = session.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            let outputs = session
                .run(inputs)
                .map_err(|e| EncoderError::InferenceFailed(format!("{model}: prediction: {e}")))?;
            Ok(read(&outputs))
        })?
    }
}
