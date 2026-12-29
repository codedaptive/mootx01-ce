use super::check_gliclass_graph::check_gliclass_graph;
use super::onnx_gliclass_scorer::OnnxGliclassScorer;
use super::member_inputs;
use crate::gliclass_member::{onnx_gliclass_member_files, MEMBER_MANIFEST};
use crate::gliclass_runtime::{load_prompt_tokenizer, GliclassRuntimeBackend, PromptTokens};
use crate::onnx_graph::{onnx_ladder_session, onnx_member_keys};
use crate::GliclassMemberManifest;
use model_runtime_kit::{runtime_failure_for_walk, ModelComputeUnit, RuntimeFailure};
use ort::session::Session;
use ort::value::ValueType;
use std::collections::BTreeMap;
use std::path::Path;

pub fn load_onnx_gliclass_member(directory: &Path) -> Result<GliclassRuntimeBackend, RuntimeFailure> {
    let manifest =
        GliclassMemberManifest::load(directory, "gliclass-onnx").map_err(|_| RuntimeFailure::UnsupportedPackage)?;
    let keys = std::fs::read(directory.join(MEMBER_MANIFEST)).map_err(|_| RuntimeFailure::UnsupportedPackage)?;
    if !onnx_member_keys(&keys, member_inputs(manifest.text_features)) {
        return Err(RuntimeFailure::UnsupportedPackage);
    }
    onnx_gliclass_member_files(directory).map_err(|_| RuntimeFailure::AssetMismatch)?;
    let tokenizer = load_prompt_tokenizer(&directory.join("tokenizer.json"))?;
    let pad = PromptTokens::read(&tokenizer)?.pad;
    let folder = directory.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    onnx_runtime_lib::initialize(None).map_err(|_| RuntimeFailure::UnavailableBackend)?;
    let session = onnx_ladder_session(&format!("gliclass finder member {folder}"), ModelComputeUnit::NeuralEngine,
        &directory.join("model.onnx"), |_| Ok(BTreeMap::new()), |_| RuntimeFailure::AssetMismatch,
        |session, inputs, outputs| {
            check_gliclass_graph(inputs, outputs, logits_width(session), manifest.labels.len(), manifest.text_features)
                .map_err(|_| RuntimeFailure::AssetMismatch)
        })
        .map_err(|failure| runtime_failure_for_walk(failure, |error| error))?;
    let scorer = OnnxGliclassScorer {
        session,
        length: manifest.sequence_length,
        max_labels: manifest.max_labels,
        pooling: manifest.class_token_pooling,
        pad,
        text_features: manifest.text_features,
    };
    GliclassRuntimeBackend::with_scorer(tokenizer, manifest.shape(), manifest.text_features, Box::new(scorer))
}

fn logits_width(session: &Session) -> Option<i64> {
    session.outputs.iter().find(|output| output.name == "logits").and_then(|output| match &output.output_type {
        ValueType::Tensor { shape, .. } => shape.last().copied(),
        _ => None,
    })
}
