#![cfg(windows)]

#[path = "winml_test_support.rs"]
mod support;

use onnx_runtime_lib::{initialize, install_execution_providers, ProviderInstall};

#[test]
fn vitisai_install_is_ready_with_a_library_file() {
    initialize(Some(&support::runtime_library())).expect("initialize ONNX Runtime");
    let outcomes = install_execution_providers().expect("install execution providers");
    assert!(
        matches!(outcomes.iter().find(|(name, _)| *name == "VitisAIExecutionProvider"),
            Some((_, ProviderInstall::Ready(path))) if path.is_file()),
        "VitisAI must be ready with a library file; outcomes: {outcomes:?}"
    );
}
