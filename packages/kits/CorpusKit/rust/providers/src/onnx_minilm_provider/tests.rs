// codechi:test rit
use std::fmt::Debug;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use corpus_kit::encoder::{EncoderError, SpanInference};
use engram_lib::Engram;
use substrate_ml::float_simhash::project;
use synapsekit::{EmbeddingProvider, SynapseKitError};

use super::OnnxMiniLMProvider;

const SEED: u64 = 0x4F4E_4E58_4D4C_4D31;

#[derive(Clone, Copy)]
enum Reply {
    Width(usize),
    RowShort,
    Fails,
}

struct StandIn {
    reply: Reply,
    calls: Arc<AtomicUsize>,
}

fn pooled_for(text: &str) -> Vec<f32> {
    text.bytes().next().map_or(Vec::new(), |lead| {
        (0..384usize).map(|i| if (i * usize::from(lead)) % 3 == 0 { 1.5 } else { -0.5 }).collect()
    })
}

impl SpanInference for StandIn {
    fn pooled_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        match self.reply {
            Reply::Fails => Err(EncoderError::InferenceFailed("stand-in down".to_string())),
            Reply::Width(width) => Ok(texts.iter().map(|text| pooled_for(text).into_iter().take(width).collect()).collect()),
            Reply::RowShort => Ok(texts.iter().skip(1).map(|text| pooled_for(text)).collect()),
        }
    }
}

fn provider(reply: Reply) -> (OnnxMiniLMProvider, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let stand_in = StandIn { reply, calls: Arc::clone(&calls) };
    (OnnxMiniLMProvider::from_inference(Box::new(stand_in)), calls)
}

fn assert_failed<T: Debug>(result: Result<T, SynapseKitError>, case: &str) {
    match result {
        Err(SynapseKitError::EmbeddingFailed(message)) => {
            assert!(message.contains("onnx-minilm-l6-v2"), "{case}: {message}")
        }
        other => panic!("{case}: expected EmbeddingFailed, got {other:?}"),
    }
}

#[test]
fn constants_name_the_onnx_asset() {
    let (p, _) = provider(Reply::Width(384));
    assert_eq!(OnnxMiniLMProvider::MODEL_ID, "onnx-minilm-l6-v2");
    assert_eq!(OnnxMiniLMProvider::MODEL_VERSION, "MiniLM-L6-v2-r1_l256");
    assert_eq!(OnnxMiniLMProvider::DIMENSION, 384);
    assert_eq!(OnnxMiniLMProvider::PROJECTION_SEED, 0x4F4E_4E58_4D4C_4D31);
    assert_eq!(p.model_id(), "onnx-minilm-l6-v2");
    assert_eq!(p.model_version(), "MiniLM-L6-v2-r1_l256");
    for (name, other) in [("MiniLMText", 0x4D49_4E4C_4D5F_7631u64), ("RI", 0x5249_5F56_315F_4D58), ("LSA", 0x4C53_415F_5631_5F4D)] {
        assert_ne!(OnnxMiniLMProvider::PROJECTION_SEED, other, "{name}");
    }
}

#[test]
fn a_text_embeds_as_its_pooled_floats_and_their_projection() {
    for text in ["a", "b", "a longer text"] {
        let (p, calls) = provider(Reply::Width(384));
        let pooled = pooled_for(text);
        let engram = project(&pooled, SEED);
        assert_eq!(p.embed_float(text).unwrap(), pooled, "{text}: embed_float");
        assert_eq!(p.embed(text).unwrap(), engram, "{text}: embed");
        let before = calls.load(Ordering::SeqCst);
        assert_eq!(p.embed_pair(text).unwrap(), (engram, pooled), "{text}: embed_pair");
        assert_eq!(calls.load(Ordering::SeqCst) - before, 1, "{text}: embed_pair seam calls");
    }
}

#[test]
fn empty_text_never_reaches_the_seam() {
    let (p, calls) = provider(Reply::Fails);
    assert_eq!(p.embed("").unwrap(), Engram::ZERO, "embed");
    assert_eq!(p.embed_float("").unwrap(), Vec::<f32>::new(), "embed_float");
    assert_eq!(p.embed_pair("").unwrap(), (Engram::ZERO, Vec::new()), "embed_pair");
    assert_eq!(p.embed_batch(&["", ""]).unwrap(), vec![Engram::ZERO, Engram::ZERO], "embed_batch");
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn embed_batch_puts_zero_at_empty_positions() {
    let (p, calls) = provider(Reply::Width(384));
    let expected = vec![project(&pooled_for("a"), SEED), Engram::ZERO, project(&pooled_for("b"), SEED)];
    assert_eq!(p.embed_batch(&["a", "", "b"]).unwrap(), expected);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn a_seam_failure_or_a_short_vector_is_embedding_failed() {
    for (case, reply) in [("seam error", Reply::Fails), ("383 floats", Reply::Width(383)), ("one row short", Reply::RowShort)] {
        let (p, _) = provider(reply);
        assert_failed(p.embed("a"), &format!("{case}: embed"));
        assert_failed(p.embed_float("a"), &format!("{case}: embed_float"));
        assert_failed(p.embed_pair("a"), &format!("{case}: embed_pair"));
        assert_failed(p.embed_batch(&["a", "", "b"]), &format!("{case}: embed_batch"));
    }
}
