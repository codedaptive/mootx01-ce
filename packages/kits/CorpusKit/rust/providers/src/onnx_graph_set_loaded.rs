//! What a probe-session load hands back to `OnnxGraphSet`.

use corpus_kit::encoder::ComputePlacement;
use onnx_runtime_lib::ProviderList;
use ort::session::Session;

/// A provider list a probe session accepted, with that session.
pub(super) struct Loaded {
    pub(super) list: ProviderList,
    pub(super) placement: ComputePlacement,
    pub(super) session: Session,
}
