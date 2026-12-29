#![cfg(windows)]

#[path = "winml_test_support.rs"]
mod support;

use std::collections::BTreeMap;
use std::fs;

use onnx_runtime_lib::{initialize, provider_lists, ComputeUnit, NoProviderGap, RungProviders};

#[test]
fn absent_winml_catalog_produces_neural_engine_gap() {
    let library = support::runtime_library();
    let copy_dir = support::fresh_dir("no-catalog");
    for entry in fs::read_dir(library.parent().expect("runtime library parent")).expect("read runtime folder") {
        let entry = entry.expect("read runtime folder entry");
        if entry.file_type().expect("read file type").is_file()
            && entry.file_name() != "Microsoft.Windows.AI.MachineLearning.dll"
        {
            fs::copy(entry.path(), copy_dir.join(entry.file_name())).expect("copy runtime file");
        }
    }
    assert!(!copy_dir.join("Microsoft.Windows.AI.MachineLearning.dll").exists());
    initialize(Some(&copy_dir.join(library.file_name().expect("runtime library filename"))))
        .expect("initialize copied ONNX Runtime");
    match provider_lists(ComputeUnit::NeuralEngine, Some(support::fresh_dir("gap-cache").as_path()), &BTreeMap::new())
        .expect("resolve neural-engine providers")
    {
        RungProviders::Gap(gap) => {
            assert_eq!(gap, NoProviderGap { unit: ComputeUnit::NeuralEngine });
            assert_eq!(gap.to_string(), "no neural-engine provider in this library");
        }
        RungProviders::Lists(lists) => {
            panic!("expected a gap, got providers: {:?}", lists.iter().map(|list| list.name).collect::<Vec<_>>());
        }
    }
}
