use corpus_kit::encoder::EncoderModelSpec;
use corpus_kit_providers::hosting::span_encoder_loader_for;
use model_runtime_kit::{HostedTextKind, ModelComputeUnit};

use crate::onnx_assets_root::onnx_assets_root;

const MINILM_DIMENSION: usize = 384;

#[test]
fn floor_span_encoder_loader_encodes_on_cpu() {
    let Some(root) = onnx_assets_root("span_encoder_loader_for_live", "the floor span encoder loader test") else { return; };
    let spec = EncoderModelSpec::floor();
    let model_dir = root.join(&spec.model_id);
    if !model_dir.is_dir() {
        eprintln!("span_encoder_loader_for_live: {} absent; the floor span encoder loader test did not run", model_dir.display());
        return;
    }
    let loader = span_encoder_loader_for(spec.clone(), model_dir);
    let encoder = loader(&spec.model_id, ModelComputeUnit::Cpu).expect("the floor span encoder must load on the CPU");
    let spans = encoder.encode(&["she painted in brazil".to_string()], HostedTextKind::Span).expect("the span must encode");
    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0].len(), MINILM_DIMENSION);
}
