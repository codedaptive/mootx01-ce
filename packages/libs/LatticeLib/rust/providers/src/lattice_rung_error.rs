use model_runtime_kit::RuntimeFailure;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LatticeRungError {
    pub(crate) failure: RuntimeFailure,
    pub(crate) text: String,
}
