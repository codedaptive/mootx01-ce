use std::collections::BTreeMap;
use super::{BackendLoader, BackendRegistration, MootAIOperation, PairScorerLoader, SpanEncoderLoader};

/// The loaders a `ModelHost` builds models with, supplied by the kits that own
/// the models; the host holds no model code.
#[derive(Default)]
pub struct ModelHostLoaders {
    /// Span encoder loaders by model id.
    pub span_encoders: BTreeMap<String, SpanEncoderLoader>,
    /// Pair scorer loaders by model id.
    pub pair_scorers: BTreeMap<String, PairScorerLoader>,
    /// The catch-all loader of runtime packages, used when no registration
    /// in `backend_registrations` matches.
    pub backends: Option<BackendLoader>,
    /// Each kit's loader for the packages it owns (`register_backend`).
    pub backend_registrations: Vec<BackendRegistration>,
    /// The envelope operations other kits serve (`register_operation`).
    pub operations: Vec<MootAIOperation>,
}
