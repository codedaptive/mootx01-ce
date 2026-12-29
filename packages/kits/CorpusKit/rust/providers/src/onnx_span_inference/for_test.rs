use crate::onnx_graph_set::OnnxGraphSet;
use crate::onnx_input_form::OnnxInputForm;
use crate::onnx_tokenizer::OnnxTokenizer;

use super::OnnxSpanInference;

impl OnnxSpanInference {
    pub fn for_test(graphs: OnnxGraphSet, tokenizer: OnnxTokenizer, dim: usize, model_id: &str) -> Self {
        Self { graphs, form: OnnxInputForm::Ids, tokenizer, dim, model_id: model_id.into() }
    }

    pub fn graphs_for_test(&self) -> &OnnxGraphSet {
        &self.graphs
    }
}
