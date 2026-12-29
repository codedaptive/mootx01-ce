#![cfg(windows)]

#[path = "winml_test_support.rs"]
mod support;

use std::collections::BTreeMap;

use onnx_runtime_lib::{initialize, provider_lists, ComputeUnit, ProviderEntry, RungProviders};

#[test]
fn neural_engine_lists_vitisai_plugin_first() {
    initialize(Some(&support::runtime_library())).expect("initialize ONNX Runtime");
    let lists = match provider_lists(ComputeUnit::NeuralEngine, Some(support::fresh_dir("lists").as_path()), &BTreeMap::new())
        .expect("resolve neural-engine providers")
    {
        RungProviders::Lists(lists) => lists,
        RungProviders::Gap(gap) => panic!("{gap}"),
    };
    assert_eq!(lists[0].name, "vitisai");
    assert!(matches!(&lists[0].entry, ProviderEntry::WinMlPlugin(_)));
}
