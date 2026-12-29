mod categories_columns;
mod category_probabilities;
mod member_tokenizer;
mod onnx_arctic_member_files;
mod onnx_arctic_member_impl;
mod onnx_arctic_member_parts;
mod onnx_arctic_member_scoring;
#[cfg(test)]
mod test_support;

pub use onnx_arctic_member_files::onnx_arctic_member_files;

use crate::onnx_graph::ArcticOnnxSlot;
use member_tokenizer::MemberTokenizer;
use std::ops::Range;

const INVALID_MEMBER: &str = "invalid Arctic finder member";

pub struct OnnxArcticMember {
    labels: Vec<String>,
    temperature: f64,
    columns: Range<usize>,
    length: usize,
    tokenizer: MemberTokenizer,
    session: ArcticOnnxSlot,
}
