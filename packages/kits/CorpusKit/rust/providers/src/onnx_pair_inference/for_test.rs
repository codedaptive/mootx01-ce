use crate::onnx_graph_set::OnnxGraphSet;
use crate::onnx_pair_form::OnnxPairForm;
use crate::onnx_tokenizer::OnnxTokenizer;

use super::OnnxPairInference;

impl OnnxPairInference {
    pub fn for_test(graphs: OnnxGraphSet, tokenizer: OnnxTokenizer, model_id: &str) -> Self {
        Self { graphs, tokenizer, form: OnnxPairForm::Ids, model_id: model_id.into() }
    }

    pub fn graphs_for_test(&self) -> &OnnxGraphSet {
        &self.graphs
    }
}
