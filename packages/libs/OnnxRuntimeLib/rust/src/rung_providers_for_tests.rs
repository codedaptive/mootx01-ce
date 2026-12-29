// codechi:test zit
use ort::execution_providers::{OpenVINOExecutionProvider, QNNExecutionProvider};

use super::rung_providers_for;
use crate::{ComputeUnit, NoProviderGap, ProviderEntry, ProviderList, RungProviders};

#[test]
fn no_lists_is_a_gap_and_lists_pass_through_in_order() {
    match rung_providers_for(ComputeUnit::Gpu, vec![]) {
        RungProviders::Gap(gap) => assert_eq!(gap, NoProviderGap { unit: ComputeUnit::Gpu }),
        RungProviders::Lists(lists) => panic!("expected a gap, got {lists:?}"),
    }
    let lists = vec![
        ProviderList { name: "qnn", entry: ProviderEntry::BuiltIn(QNNExecutionProvider::default().build()) },
        ProviderList { name: "openvino", entry: ProviderEntry::BuiltIn(OpenVINOExecutionProvider::default().build()) },
    ];
    match rung_providers_for(ComputeUnit::NeuralEngine, lists) {
        RungProviders::Lists(lists) => {
            let names: Vec<&str> = lists.iter().map(|list| list.name).collect();
            assert_eq!(names, ["qnn", "openvino"]);
        }
        RungProviders::Gap(gap) => panic!("expected lists, got {gap:?}"),
    }
}
