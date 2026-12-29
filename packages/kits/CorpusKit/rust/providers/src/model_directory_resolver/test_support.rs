//! The setup shared by the resolver's test files: the vendored vocabulary,
//! the fixture model directory and executable, and the scratch directory.

use std::fs;
use std::path::{Path, PathBuf};

use super::file_sets;

pub(super) const VENDORED_VOCAB: &[u8] =
    include_bytes!("../../../../Tests/Fixtures/encoder-models/minilm-l6-v2-w60/vocab.txt");

pub(super) fn write_model_directory(model_dir: &Path, model_id: &str) {
    let graph_dir = file_sets(model_id).expect("known model ID")[0].graph_dir.expect("ONNX graph directory");
    fs::create_dir_all(model_dir.join(graph_dir)).unwrap();
    fs::write(model_dir.join("vocab.txt"), VENDORED_VOCAB).unwrap();
    fs::write(model_dir.join(graph_dir).join("model.onnx"), b"placeholder").unwrap();
}

/// A placeholder executable file at `path` (its directories created), so
/// the resolver resolves it as a real install would.
pub(super) fn fixture_executable(path: &Path) -> PathBuf {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, b"#!/bin/sh\n").unwrap();
    path.to_path_buf()
}

/// A fresh, uniquely named scratch directory per call, removed when the
/// returned guard drops. The test binary runs its cases in parallel inside
/// one process, so each case needs its own directory.
pub(super) fn tempdir() -> crate::test_scratch::ScratchDir {
    crate::test_scratch::ScratchDir::new("resolver")
}
