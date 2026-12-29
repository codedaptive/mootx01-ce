// codechi:test rit
use std::fs;

use super::model_dir_for::model_dir_for_executable;
use super::test_support::{tempdir, VENDORED_VOCAB};

#[test]
fn onnx_only_cross_directory_resolves() {
    let tmp = tempdir();
    let model_dir = tmp.join("models").join("ms-marco-minilm-l6-cross-v1");
    fs::create_dir_all(model_dir.join("MsMarcoMinilmL6CrossV1")).unwrap();
    fs::write(model_dir.join("vocab.txt"), VENDORED_VOCAB).unwrap();
    fs::write(model_dir.join("MsMarcoMinilmL6CrossV1").join("model.onnx"), b"placeholder").unwrap();

    assert_eq!(
        model_dir_for_executable("ms-marco-minilm-l6-cross-v1", &tmp, None),
        Some(model_dir)
    );
}

#[test]
fn onnx_only_arctic_directory_resolves() {
    let tmp = tempdir();
    let model_dir = tmp.join("models").join("arctic-embed-s-w60");
    fs::create_dir_all(model_dir.join("ArcticEmbedS")).unwrap();
    fs::write(model_dir.join("vocab.txt"), VENDORED_VOCAB).unwrap();
    fs::write(model_dir.join("ArcticEmbedS").join("model.onnx"), b"placeholder").unwrap();

    assert_eq!(
        model_dir_for_executable("arctic-embed-s-w60", &tmp, None),
        Some(model_dir)
    );
}

/// A vocabulary alone must not be mistaken for a complete ONNX set.
#[test]
fn onnx_cross_missing_graph_directory_returns_none() {
    let tmp = tempdir();
    let model_dir = tmp.join("models").join("ms-marco-minilm-l6-cross-v1");
    fs::create_dir_all(&model_dir).unwrap();
    fs::write(model_dir.join("vocab.txt"), VENDORED_VOCAB).unwrap();

    assert_eq!(
        model_dir_for_executable("ms-marco-minilm-l6-cross-v1", &tmp, None),
        None
    );
}

/// A regular file at the graph path must not count as a graph directory.
#[test]
fn onnx_cross_graph_path_that_is_a_file_returns_none() {
    let tmp = tempdir();
    let model_dir = tmp.join("models").join("ms-marco-minilm-l6-cross-v1");
    fs::create_dir_all(&model_dir).unwrap();
    fs::write(model_dir.join("vocab.txt"), VENDORED_VOCAB).unwrap();
    fs::write(model_dir.join("MsMarcoMinilmL6CrossV1"), b"placeholder").unwrap();

    assert_eq!(
        model_dir_for_executable("ms-marco-minilm-l6-cross-v1", &tmp, None),
        None
    );
}

#[test]
fn cross_mixed_partial_set_returns_none() {
    let tmp = tempdir();
    let model_dir = tmp.join("models").join("ms-marco-minilm-l6-cross-v1");
    fs::create_dir_all(&model_dir).unwrap();
    fs::write(model_dir.join("vocab.txt"), VENDORED_VOCAB).unwrap();
    fs::write(model_dir.join("config.json"), b"placeholder").unwrap();

    assert_eq!(
        model_dir_for_executable("ms-marco-minilm-l6-cross-v1", &tmp, None),
        None
    );
}

/// An ONNX graph must not bypass vocabulary integrity verification.
#[test]
fn onnx_cross_vocab_mismatch_returns_none() {
    let tmp = tempdir();
    let model_dir = tmp.join("models").join("ms-marco-minilm-l6-cross-v1");
    fs::create_dir_all(model_dir.join("MsMarcoMinilmL6CrossV1")).unwrap();
    fs::write(model_dir.join("vocab.txt"), b"wrong-vocab").unwrap();
    fs::write(model_dir.join("MsMarcoMinilmL6CrossV1").join("model.onnx"), b"placeholder").unwrap();

    assert_eq!(
        model_dir_for_executable("ms-marco-minilm-l6-cross-v1", &tmp, None),
        None
    );
}

/// The graph directories the resolver checks are the ones the ONNX
/// loaders open; a drift would reject every ONNX-only install.
#[cfg(feature = "onnx")]
#[test]
fn onnx_artifact_constants_equal_the_loaders() {
    use crate::onnx_span_inference::artifact_name_for;
    use super::{ARCTIC_ONNX_ARTIFACT, CROSS_ENCODER_MODEL_ID, CROSS_ENCODER_ONNX_ARTIFACT, MINILM_ONNX_ARTIFACT};
    assert_eq!(ARCTIC_ONNX_ARTIFACT, artifact_name_for("arctic-embed-s-w60"));
    assert_eq!(MINILM_ONNX_ARTIFACT, artifact_name_for("minilm-l6-v2-w60"));
    assert_eq!(CROSS_ENCODER_ONNX_ARTIFACT, artifact_name_for(CROSS_ENCODER_MODEL_ID));
    assert_eq!(
        CROSS_ENCODER_ONNX_ARTIFACT,
        corpus_kit::encoder::CrossEncoderProfile::minilm_l6().artifact_name()
    );
}
