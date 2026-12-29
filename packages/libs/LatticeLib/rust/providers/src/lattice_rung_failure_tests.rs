// codechi:test rit
use std::path::Path;

use model_runtime_kit::{ModelComputeUnit, RungFailure, RuntimeFailure};
use model_runtime_kit_providers::rung_error_to_rung_failure;
use onnx_runtime_lib::{OnnxRuntimeError, RungError};

use super::lattice_rung_failure;
use crate::test_support::error;

#[test]
fn lattice_rung_failure_carries_the_runtime_failure_of_each_rung_kind() {
    let rows = [
        (
            "absent",
            RungFailure::Absent("no neural engine provider".to_string()),
            RungFailure::Absent(error(RuntimeFailure::UnavailableBackend, "no neural engine provider")),
        ),
        (
            "refused",
            RungFailure::Refused("Failed to create MLModel".to_string()),
            RungFailure::Refused(error(RuntimeFailure::ResourceDenied, "Failed to create MLModel")),
        ),
        (
            "failed",
            RungFailure::Failed("commit failed".to_string()),
            RungFailure::Failed(error(RuntimeFailure::UnavailableBackend, "commit failed")),
        ),
        (
            "asset",
            RungFailure::Asset("Protobuf parsing failed: invalid wire type".to_string()),
            RungFailure::Failed(error(RuntimeFailure::AssetMismatch, "Protobuf parsing failed: invalid wire type")),
        ),
        (
            "providers: runtime not loaded",
            rung_error_to_rung_failure(
                ModelComputeUnit::Cpu,
                RungError::Providers(OnnxRuntimeError::RuntimeNotLoaded),
                None,
                Path::new("/models/lattice.onnx"),
            ),
            RungFailure::Absent(error(
                RuntimeFailure::UnavailableBackend,
                "ONNX Runtime is not loaded: call initialize first",
            )),
        ),
    ];
    for (case, failure, expected) in rows {
        assert_eq!(lattice_rung_failure(failure), expected, "{case}");
    }
}
