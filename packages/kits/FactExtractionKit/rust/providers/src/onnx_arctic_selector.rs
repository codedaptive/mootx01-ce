mod check_selector_source_window;
mod fact_span_list_selector_for_onnx_arctic_selector;
mod head_scores;
mod onnx_arctic_selector_files;
mod onnx_arctic_selector_findings;
mod onnx_arctic_selector_load;
mod onnx_arctic_selector_parts;
mod onnx_arctic_selector_scoring;
mod onnx_selector_manifest;
mod selector_failure;
mod selector_model_files;
mod selector_parts_error;
mod standalone_output_columns;

pub use onnx_arctic_selector_files::onnx_arctic_selector_files;

pub(crate) use check_selector_source_window::check_selector_source_window;

use crate::arctic_selector::{ArcticHead, WordPieceIds};
use crate::onnx_graph::ArcticOnnxSlot;
use std::ops::Range;

pub struct OnnxArcticSelector {
    threshold: Option<f64>,
    top_k: Option<usize>,
    heads: Vec<(String, Range<usize>, ArcticHead)>,
    width: usize,
    tokenizer: WordPieceIds,
    session: ArcticOnnxSlot,
}
