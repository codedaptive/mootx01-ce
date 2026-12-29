// codechi:test rit
use corpus_kit::encoder::{ComputePlacement, PlacementUnit};
use onnx_runtime_lib::{ComputeUnit, NoProviderGap, ProviderEntry, ProviderList, RungProviders};
use ort::execution_providers::CPUExecutionProvider;

use super::{engine_check_applies, list_names};

#[test]
fn only_an_engine_session_the_lists_do_not_exclude_is_checked_for_a_refusal() {
    use PlacementUnit::{Cpu, Gpu, NeuralEngine};
    let lists = || list_names(Ok(RungProviders::Lists(vec![
        ProviderList { name: "engine-list-a", entry: ProviderEntry::BuiltIn(CPUExecutionProvider::default().build()) },
        ProviderList { name: "engine-list-b", entry: ProviderEntry::BuiltIn(CPUExecutionProvider::default().build()) },
    ])));
    let rows: Vec<(&str, PlacementUnit, &str, Result<Vec<&'static str>, String>, bool)> = vec![
        ("first engine provider among the lists", NeuralEngine, "engine-list-a", lists(), true),
        ("last engine provider among the lists", NeuralEngine, "engine-list-b", lists(), true),
        ("gpu unit", Gpu, "engine-list-a", lists(), false),
        ("cpu unit", Cpu, "engine-list-a", lists(), false),
        ("engine provider not among the lists", NeuralEngine, "other-list", lists(), false),
        ("gap", NeuralEngine, "engine-list-a", list_names(Ok(RungProviders::Gap(NoProviderGap { unit: ComputeUnit::NeuralEngine }))), true),
        ("lists unreadable", NeuralEngine, "engine-list-a", Err("no library".into()), true),
    ];
    for (name, unit, provider, names, checked) in rows {
        assert_eq!(engine_check_applies(&ComputePlacement::on(unit, provider), || names), checked, "{name}");
    }
}

#[test]
fn refusal_reason_reports_cache_clear_result() {
    use onnx_runtime_lib::OnnxRuntimeError;
    use std::path::Path;

    for (row, cleared, expected) in [
        (
            "removed",
            Ok(2),
            "the Neural Engine refused /models/encoder.onnx (transient; retry later): engine busy; the plan was discarded and 2 cache entries removed",
        ),
        (
            "not removed",
            Err(OnnxRuntimeError::CacheDirNotRemoved {
                entries: vec![("/c/7".into(), "busy".into())],
            }),
            "the Neural Engine refused /models/encoder.onnx (transient; retry later): engine busy; the plan was discarded; its cache entries could not be removed: model cache entries could not be removed: /c/7: busy",
        ),
        (
            "not listed",
            Err(OnnxRuntimeError::CacheDirNotListed {
                path: "/c".into(),
                message: "denied".into(),
            }),
            "the Neural Engine refused /models/encoder.onnx (transient; retry later): engine busy; the plan was discarded; its cache entries could not be removed: model cache directory could not be listed at /c: denied",
        ),
    ] {
        assert_eq!(super::refusal_reason(Path::new("/models/encoder.onnx"), "engine busy", cleared), expected, "{row}");
    }
}
