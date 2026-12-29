use super::{
    FileSet, ARCTIC_ONNX_ARTIFACT, CROSS_ENCODER_MODEL_ID, CROSS_ENCODER_ONNX_ARTIFACT,
    MINILM_ONNX_ARTIFACT,
};

pub(super) fn file_sets(model_id: &str) -> Option<&'static [FileSet]> {
    const MINILM: &[FileSet] = &[FileSet {
        files: &["vocab.txt"],
        graph_dir: Some(MINILM_ONNX_ARTIFACT),
    }];
    const ARCTIC: &[FileSet] = &[FileSet {
        files: &["vocab.txt"],
        graph_dir: Some(ARCTIC_ONNX_ARTIFACT),
    }];
    const CROSS: &[FileSet] = &[FileSet {
        files: &["vocab.txt"],
        graph_dir: Some(CROSS_ENCODER_ONNX_ARTIFACT),
    }];
    match model_id {
        "minilm-l6-v2-w60" => Some(MINILM),
        "arctic-embed-s-w60" => Some(ARCTIC),
        CROSS_ENCODER_MODEL_ID => Some(CROSS),
        _ => None,
    }
}

#[cfg(test)]
#[path = "file_sets_tests.rs"]
mod tests;
