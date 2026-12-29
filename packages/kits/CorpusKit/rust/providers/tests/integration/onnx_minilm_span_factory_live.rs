use corpus_kit::encoder::EncoderModelSpec;
use corpus_kit_providers::SpanEncoderFactory;
use substrate_kernel::float_vec_ops::l2_norm;

use crate::cosine::cosine;
use crate::onnx_assets_root::onnx_assets_root;

const MINILM_DIMENSION: usize = 384;
const UNIT_NORM_TOLERANCE: f32 = 1e-4;
const QUERY: &str = "where did she paint";
const TOPICAL_SPAN: &str = "she painted in brazil";
const OFF_TOPIC_SPAN: &str = "the weather in oslo";

#[test]
fn floor_span_encoder_ranks_topical_span_above_off_topic() {
    let Some(root) = onnx_assets_root("onnx_minilm_span_factory_live", "the MiniLM span factory test") else { return; };
    let spec = EncoderModelSpec::floor();
    let model_dir = root.join(&spec.model_id);
    let encoder = SpanEncoderFactory::make(&spec, &model_dir).expect("the floor span encoder must build from the MiniLM assets");
    let query = encoder.encode_query(QUERY).expect("the query must encode");
    let spans = encoder.encode_spans(&[TOPICAL_SPAN, OFF_TOPIC_SPAN]).expect("the spans must encode");
    assert_eq!(spans.len(), 2);
    for (name, vector) in [("query", &query), ("topical span", &spans[0]), ("off-topic span", &spans[1])] {
        assert_eq!(vector.len(), MINILM_DIMENSION, "{name}");
        let norm = l2_norm(vector);
        assert!((norm - 1.0).abs() <= UNIT_NORM_TOLERANCE, "{name}: L2 norm {norm} is not unit");
    }
    let topical = cosine(&query, &spans[0]);
    let off_topic = cosine(&query, &spans[1]);
    assert!(topical > off_topic, "topical cosine {topical} must exceed off-topic cosine {off_topic}");
}
