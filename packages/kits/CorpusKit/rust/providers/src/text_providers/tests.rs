// codechi:test rit
use super::*;
use engram_lib::Engram;
use synapsekit::{EmbeddingProvider, SynapseKitError};

#[test]
fn minilm_projects_same_input_to_same_engram() {
    let p = MiniLMTextProvider::new(|_| Ok(vec![0.1f32; 384]));
    let a = p.embed("first text").unwrap();
    let b = p.embed("first text").unwrap();
    assert_eq!(a, b, "same input must produce the same engram");
}

#[test]
fn empty_input_short_circuits_before_the_seam() {
    // MiniLM (always compiled) must not reach the host closure on empty input.
    let bomb = |_: &[i32]| -> Result<Vec<f32>, String> {
        Err("inference must not be called on empty input".to_string())
    };
    let mini = MiniLMTextProvider::new(bomb);
    assert_eq!(mini.embed("").unwrap(), Engram::ZERO);
    assert!(mini.embed_float("").unwrap().is_empty());
}

#[test]
fn float_lane_returns_the_pooled_vector() {
    let p = MiniLMTextProvider::new(|_| Ok(vec![0.25f32; 384]));
    let floats = p.embed_float("anything").unwrap();
    assert_eq!(floats.len(), 384);
    assert!(floats.iter().all(|&f| f == 0.25));
}

#[test]
fn host_inference_error_surfaces_as_embedding_failed() {
    let p = MiniLMTextProvider::new(|_| Err("model not loaded".to_string()));
    match p.embed("text") {
        Err(SynapseKitError::EmbeddingFailed(msg)) => assert!(msg.contains("model not loaded")),
        other => panic!("expected EmbeddingFailed, got {other:?}"),
    }
}
