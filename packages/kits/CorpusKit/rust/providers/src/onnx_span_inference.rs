use std::path::Path;

use corpus_kit::encoder::{ComputePlacement, EncoderError, EncoderModelSpec, PlacementUnit, SpanInference};

use crate::onnx_graph_set::{read_f16_output, OnnxGraphSet};
use crate::onnx_input_form::OnnxInputForm;
use crate::onnx_tokenizer::OnnxTokenizer;
use crate::shape_ladder::InferenceShape;
use crate::span_encoder_factory::VOCABULARY_FILE_NAME;

mod artifact_name_for;
#[cfg(feature = "test-seams")]
mod for_test;
pub use artifact_name_for::artifact_name_for;

/// The input and output names the export fixes.
pub const INPUT_IDS: &str = "input_ids";
pub const ATTENTION_MASK: &str = "attention_mask";
pub const POOLED: &str = "pooled";

/// ONNX Runtime pooled inference over a batch of texts.
pub struct OnnxSpanInference {
    graphs: OnnxGraphSet,
    form: OnnxInputForm,
    tokenizer: OnnxTokenizer,
    dim: usize,
    model_id: String,
}

impl OnnxSpanInference {
    /// The artifact name under `model_dir` the manifest's `onnx_dir` entry
    /// carries for `spec`: `<model_dir>/<artifact>/` holds the graphs.
    pub fn artifact_name(spec: &EncoderModelSpec) -> String {
        artifact_name_for(&spec.model_id)
    }

    pub fn load(spec: &EncoderModelSpec, model_dir: &Path, unit: PlacementUnit) -> Result<Self, EncoderError> {
        let artifact = Self::artifact_name(spec);
        let cache_dir = onnx_runtime_lib::default_cache_dir();
        let graphs = OnnxGraphSet::open(&model_dir.join(&artifact), &artifact, &spec.model_id, &cache_dir, unit)?;
        let form = OnnxInputForm::from_input_names(graphs.input_names(), &spec.model_id)?;
        let tokenizer = OnnxTokenizer::from_vocabulary(&model_dir.join(VOCABULARY_FILE_NAME), spec.max_sequence)
            .map_err(EncoderError::LoadFailed)?;
        Ok(Self { graphs, form, tokenizer, dim: spec.dim, model_id: spec.model_id.clone() })
    }

    /// The shapes the asset carries.
    pub fn shapes(&self) -> &[InferenceShape] {
        self.graphs.ladder().shapes()
    }

    fn run(&self, token_lists: &[&Vec<u32>], shape: InferenceShape) -> Result<Vec<Vec<f32>>, EncoderError> {
        let inputs = self.form.inputs(token_lists, shape, self.tokenizer.pad_id(), &self.model_id)?;
        let (dim, model_id) = (self.dim, self.model_id.clone());
        let pooled = self.graphs.run(shape, inputs, move |outputs| {
            read_f16_output(outputs, POOLED, &[shape.rows, dim], &model_id)
        })?;
        Ok((0..token_lists.len()).map(|row| pooled[row * self.dim..(row + 1) * self.dim].to_vec()).collect())
    }
}

/// The `[rows, length]` row-major `input_ids` (int32) and `attention_mask`
/// (fp16) of one chunk padded onto `shape`: real tokens then `pad_id` with
/// mask 0; the rows past the chunk all pad and all mask 0. A list that is
/// empty (text with no tokens) is a real row of masked pad, so every row has
/// a position for the model to read.
pub fn pad_chunk(token_lists: &[&Vec<u32>], shape: InferenceShape, pad_id: u32) -> (Vec<i32>, Vec<half::f16>) {
    let mut ids = vec![pad_id as i32; shape.cells()];
    let mut mask = vec![half::f16::ZERO; shape.cells()];
    for (row, tokens) in token_lists.iter().enumerate() {
        let base = row * shape.length;
        for (i, &token) in tokens.iter().enumerate() {
            ids[base + i] = token as i32;
            mask[base + i] = half::f16::ONE;
        }
    }
    (ids, mask)
}

impl SpanInference for OnnxSpanInference {
    fn pooled_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        let mut out = vec![Vec::new(); texts.len()];
        let mut live: Vec<(usize, Vec<u32>)> = Vec::new();
        for (index, text) in texts.iter().enumerate() {
            if !text.is_empty() {
                let tokens = self.tokenizer.encode(text).map_err(EncoderError::InferenceFailed)?;
                live.push((index, tokens));
            }
        }
        let vectors = self.graphs.ladder().run_planned(&live, |item| item.1.len(), |chunk, shape| {
            let lists: Vec<&Vec<u32>> = chunk.iter().map(|item| &item.1).collect();
            self.run(&lists, shape)
        })?;
        for ((index, _), vector) in live.into_iter().zip(vectors) {
            out[index] = vector;
        }
        Ok(out)
    }

    fn compute_placement(&self) -> Option<ComputePlacement> {
        Some(self.graphs.placement())
    }

    fn dead_reason(&self) -> Option<String> {
        self.graphs.dead_reason()
    }
}
