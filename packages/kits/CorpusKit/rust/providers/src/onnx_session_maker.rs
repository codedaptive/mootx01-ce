use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use corpus_kit::encoder::EncoderError;
use onnx_runtime_lib::{
    apply_provider_list, open_rung_session, provider_lists, ComputeUnit, ListRefusal, ListRefusalClass, OnnxRuntimeError,
    ProviderList, RungError, RungProviders,
};
use ort::session::Session;

use crate::call_op::CallOp;
use crate::shape_ladder::InferenceShape;

/// The graph directory, the artifact and the intra-op thread count of every
/// session a graph set creates.
#[derive(Clone)]
pub(crate) struct OnnxSessionMaker {
    directory: PathBuf,
    artifact: String,
    intra_threads: usize,
    cache_dir: Result<PathBuf, OnnxRuntimeError>,
}

impl OnnxSessionMaker {
    pub(crate) fn new(directory: PathBuf, artifact: String, intra_threads: usize,
                      cache_dir: Result<PathBuf, OnnxRuntimeError>) -> Self {
        Self { directory, artifact, intra_threads, cache_dir }
    }

    pub(crate) fn artifact(&self) -> &str {
        &self.artifact
    }

    /// `<directory>/<artifact>-<entrypoint>.onnx`.
    pub(crate) fn graph_path(&self, shape: InferenceShape) -> PathBuf {
        self.directory.join(format!("{}-{}.onnx", self.artifact, shape.entrypoint_name()))
    }

    pub(crate) fn cache_dir(&self) -> &Result<PathBuf, OnnxRuntimeError> {
        &self.cache_dir
    }

    pub(crate) fn rung_cache_dir(&self, unit: ComputeUnit) -> Result<Option<&Path>, OnnxRuntimeError> {
        onnx_runtime_lib::rung_cache_dir_from_default(unit, &self.cache_dir)
    }

    pub(crate) fn open_rung(&self, shape: InferenceShape, unit: ComputeUnit) -> Result<(Session, ProviderList), RungError> {
        let threads = self.intra_threads;
        let cache_dir = self.rung_cache_dir(unit).map_err(RungError::Providers)?;
        let opened = open_rung_session(unit, &self.graph_path(shape), cache_dir, &BTreeMap::new(),
            |builder| builder.with_intra_threads(threads)?.with_inter_threads(1))?;
        let list = match provider_lists(unit, cache_dir, &BTreeMap::new()).map_err(RungError::Providers)? {
            RungProviders::Lists(lists) => lists.into_iter().find(|list| list.name == opened.placement),
            RungProviders::Gap(_) => None,
        };
        let list = list.ok_or_else(|| RungError::Failed { unit, refusals: vec![ListRefusal {
            list: opened.placement,
            class: ListRefusalClass::Other,
            error: "the list that opened the model is not among the rung's provider lists".into(),
        }] })?;
        Ok((opened.session, list))
    }

    pub(crate) fn rung_opening(&self, shape: InferenceShape, unit: ComputeUnit)
        -> impl CallOp<Result<(Session, ProviderList), RungError>> {
        let maker = self.clone();
        move || Ok(maker.open_rung(shape, unit))
    }

    pub(crate) fn create(&self, shape: InferenceShape, list: &ProviderList) -> Result<Session, String> {
        let path = self.graph_path(shape);
        Session::builder()
            .and_then(|builder| builder.with_intra_threads(self.intra_threads))
            .and_then(|builder| builder.with_inter_threads(1))
            .map_err(|e| e.to_string())
            .and_then(|builder| apply_provider_list(builder, list).map_err(|e| e.to_string()))
            .and_then(|builder| builder.commit_from_file(&path).map_err(|e| e.to_string()))
            .map_err(|e| format!("{}: {e}", path.display()))
    }

    pub(crate) fn creation(&self, shape: InferenceShape, list: &ProviderList) -> impl CallOp<Session> {
        let maker = self.clone();
        let list = list.clone();
        move || maker.create(shape, &list).map_err(EncoderError::LoadFailed)
    }
}

#[cfg(test)]
#[path = "onnx_session_maker_tests.rs"]
mod tests;
