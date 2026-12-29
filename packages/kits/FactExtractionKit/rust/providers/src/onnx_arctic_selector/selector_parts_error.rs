use model_runtime_kit::RuntimeFailure;

/// Why a selector package's parts could not be read. The two callers report it differently:
/// `onnx_arctic_selector_files` returns the text, and `OnnxArcticSelector::load` keeps the runtime code.
pub(super) enum SelectorPartsError {
    /// A manifest, template, output-column or vocabulary check failed; the text names which.
    Invalid(String),
    /// The model files could not be listed (`selector_model_files`), with the code the spec names.
    Failure(RuntimeFailure),
}
