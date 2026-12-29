// codechi:test zit
// A RuntimeFailure displays as its wire name (MODELRUNTIMEKIT_SPEC, the `runtimeFailure`
// response field): the same text as protocol::runtime_failure_name and Swift's String(describing:).
use model_runtime_kit::{
    process_policy::EngineRefusalRule, protocol::runtime_failure_name, rung_reason, walk_under_rule, ModelCompiledEntry, ModelComputeUnit,
    runtime_failure_for_walk, ModelPlacements, RungFailure, RuntimeFailure,
};

#[test]
fn runtime_failure_display_is_the_wire_name() {
    for (failure, expected) in [
        (RuntimeFailure::UnsupportedPackage, "unsupportedPackage"),
        (RuntimeFailure::AssetMismatch, "assetMismatch"),
        (RuntimeFailure::UnavailableBackend, "unavailableBackend"),
        (RuntimeFailure::ResourceDenied, "resourceDenied"),
        (RuntimeFailure::Cancelled, "cancelled"),
        (RuntimeFailure::DeadlineExceeded, "deadlineExceeded"),
        (RuntimeFailure::InferenceFailed, "inferenceFailed"),
        (RuntimeFailure::RequestLimitExceeded, "requestLimitExceeded"),
        (RuntimeFailure::MalformedOutput, "malformedOutput"),
        (RuntimeFailure::ReservedMarker, "reservedMarker"),
    ] {
        assert_eq!(failure.to_string(), expected, "{expected}: Display");
        assert_eq!(failure.to_string(), runtime_failure_name(&failure), "{expected}: runtime_failure_name");
    }
}

// The ladder's text for a refused rung carries the failure's wire name. Same "<unit>: <reason>"
// shape as Swift ModelComputeLadderTests `aGPUFailureLoadsOnTheCPU` (there the reason is
// "gpu load failed"); Swift's String(describing:) of `.inferenceFailed` is "inferenceFailed".
#[test]
fn ladder_reason_carries_the_runtime_failure_wire_name() {
    assert_eq!(rung_reason(&RuntimeFailure::InferenceFailed), "inferenceFailed");
    let placements = ModelPlacements::default();
    let (_, placement) = walk_under_rule(
        "judge", None, ModelComputeUnit::Gpu, &[], &placements, EngineRefusalRule::FallBack, || false, || {}, |_| ModelCompiledEntry::None,
        |unit| if unit == ModelComputeUnit::Gpu { Err(RungFailure::Failed(RuntimeFailure::InferenceFailed)) } else { Ok("cpu") },
    ).map_err(|failure| runtime_failure_for_walk(failure, |error| error)).expect("the CPU rung loads");
    assert_eq!(placement.unit, ModelComputeUnit::Cpu);
    assert_eq!(placement.fallback_reason, Some("gpu: inferenceFailed".to_string()));
}
