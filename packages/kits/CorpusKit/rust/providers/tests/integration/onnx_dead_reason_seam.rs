// codechi:test zit
use corpus_kit::encoder::{CrossEncoderProfile, EncoderError, EncoderModelSpec, PairInference, PairScorer,
    ProviderPairScorer, ProviderSpanEncoder, SpanEncoder, SpanInference};
use corpus_kit_providers::onnx_graph_set::OnnxGraphSet;
use corpus_kit_providers::onnx_tokenizer::OnnxTokenizer;
use corpus_kit_providers::{OnnxPairInference, OnnxSpanInference};

use crate::scratch::ScratchDir;

const DEAD: &str = "model-r: dead since prediction threw an error";
fn kill(graphs: &OnnxGraphSet) {
    let run = graphs.gate_for_test().run("prediction", || -> Result<(), _> {
        Err(EncoderError::InferenceFailed("marker 41".into()))
    });
    assert_eq!(run, Err(EncoderError::InferenceFailed("marker 41".into())));
}

#[test]
fn onnx_inferences_and_providers_report_the_graph_set_dead_reason() {
    let scratch = ScratchDir::new("onnx-dead-reason");
    let vocab = scratch.path().join("vocab.txt");
    std::fs::write(&vocab, "[PAD]\n[UNK]\n[CLS]\n[SEP]\n").unwrap();
    let tokenizer = || OnnxTokenizer::from_vocabulary(&vocab, 8).unwrap();
    let spec = EncoderModelSpec { model_id: "m".into(), dim: 3, ..EncoderModelSpec::floor() };
    let profile = CrossEncoderProfile { model_id: "m".into(), ..CrossEncoderProfile::minilm_l6() };
    for dead in [false, true] {
        let expected = dead.then_some(DEAD);
        let span = OnnxSpanInference::for_test(OnnxGraphSet::for_test(), tokenizer(), 3, "m");
        let pair = OnnxPairInference::for_test(OnnxGraphSet::for_test(), tokenizer(), "m");
        assert_eq!(span.dead_reason(), None, "span before");
        assert_eq!(pair.dead_reason(), None, "pair before");
        if dead {
            kill(span.graphs_for_test());
            kill(pair.graphs_for_test());
        }
        assert_eq!(span.dead_reason().as_deref(), expected, "span dead {dead}");
        assert_eq!(pair.dead_reason().as_deref(), expected, "pair dead {dead}");
        let encoder = ProviderSpanEncoder::new(spec.clone(), Box::new(span), 1);
        let scorer = ProviderPairScorer::new(profile.clone(), Box::new(pair), 1);
        assert_eq!(SpanEncoder::dead_reason(&encoder).as_deref(), expected, "encoder dead {dead}");
        assert_eq!(PairScorer::dead_reason(&scorer).as_deref(), expected, "scorer dead {dead}");
    }
}
