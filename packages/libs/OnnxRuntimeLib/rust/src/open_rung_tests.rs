// codechi:test zit
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use super::open_rung;
use crate::describe_provider_lists::describe_provider_lists;
use crate::provider_platform::ProviderPlatform;
use crate::resolve_entry::resolve_entry;
use crate::resolved_lists::resolved_lists;
use crate::rung_providers_for::rung_providers_for;
use crate::test_setup::{open_rung_row as row, OpenRungRow as Row, StandInSessionBuilder};
use crate::{ComputeUnit, ListRefusal, ListRefusalClass, NoProviderGap, OnnxRuntimeError, RungError};

#[test]
fn a_rung_opens_on_the_first_list_that_applies_and_commits() {
    let no_device = OnnxRuntimeError::NoProviderDevice { provider: "CUDAExecutionProvider".to_string(), unit: ComputeUnit::Gpu };
    let vitis_refused = OnnxRuntimeError::OrtStatus { message: "vitisai refused the options".to_string() };
    let (linux, gpu, npu, cpu) = (ProviderPlatform::Linux, ComputeUnit::Gpu, ComputeUnit::NeuralEngine, ComputeUnit::Cpu);
    let (no_file, protobuf, other) = (ListRefusalClass::NoSuchFile, ListRefusalClass::InvalidProtobuf, ListRefusalClass::Other);
    let rows = [
        Row {
            expected: Ok(("openvino", vec!["openvino"])),
            applied: &["openvino"],
            committed: &["openvino"],
            ..row("skip a list the library lacks", linux, npu, &["openvino"])
        },
        Row {
            apply_refusals: vec![("cuda", no_device)],
            expected: Ok(("migraphx", vec!["migraphx"])),
            base_calls: 2,
            applied: &["cuda", "migraphx"],
            committed: &["migraphx"],
            ..row("apply refused, next list", linux, gpu, &["cuda", "migraphx"])
        },
        Row {
            commit_refusals: &[("cuda", ListRefusalClass::Other, "cuda refused the graph")],
            expected: Ok(("migraphx", vec!["migraphx"])),
            base_calls: 2,
            applied: &["cuda", "migraphx"],
            committed: &["cuda", "migraphx"],
            ..row("commit refused, next list on a fresh builder", linux, gpu, &["cuda", "migraphx"])
        },
        Row {
            commit_refusals: &[
                ("vitisai", ListRefusalClass::InvalidProtobuf, "bad model"),
                ("openvino", ListRefusalClass::InvalidProtobuf, "bad model"),
            ],
            expected: Err(RungError::Failed {
                unit: npu,
                refusals: vec![
                    ListRefusal { list: "vitisai", class: protobuf, error: "bad model".to_string() },
                    ListRefusal { list: "openvino", class: protobuf, error: "bad model".to_string() },
                ],
            }),
            base_calls: 2,
            applied: &["vitisai", "openvino"],
            committed: &["vitisai", "openvino"],
            ..row("a bad model fails every commit", linux, npu, &["vitisai", "openvino"])
        },
        Row {
            apply_refusals: vec![("vitisai", vitis_refused)],
            commit_refusals: &[("openvino", ListRefusalClass::InvalidGraph, "openvino refused the graph")],
            expected: Err(RungError::Failed {
                unit: npu,
                refusals: vec![
                    ListRefusal { list: "vitisai", class: other, error: "vitisai refused the options".to_string() },
                    ListRefusal { list: "openvino", class: ListRefusalClass::InvalidGraph, error: "openvino refused the graph".to_string() },
                ],
            }),
            base_calls: 2,
            applied: &["vitisai", "openvino"],
            committed: &["openvino"],
            ..row("every list refused", linux, npu, &["vitisai", "openvino"])
        },
        Row {
            expected: Err(RungError::Gap(NoProviderGap { unit: gpu })),
            base_calls: 0,
            ..row("no list carried is the gap", linux, gpu, &[])
        },
        Row {
            base_refusals: &[(1, ListRefusalClass::Other, "session builder refused")],
            expected: Ok(("migraphx", vec!["migraphx"])),
            base_calls: 2,
            applied: &["migraphx"],
            committed: &["migraphx"],
            ..row("a base failure is that list's refusal, next list opens", linux, gpu, &["cuda", "migraphx"])
        },
        Row {
            base_refusals: &[(1, ListRefusalClass::NoSuchFile, "no memory"), (2, ListRefusalClass::Other, "no memory")],
            expected: Err(RungError::Failed {
                unit: gpu,
                refusals: vec![
                    ListRefusal { list: "cuda", class: no_file, error: "no memory".to_string() },
                    ListRefusal { list: "migraphx", class: other, error: "no memory".to_string() },
                ],
            }),
            base_calls: 2,
            applied: &[],
            committed: &[],
            ..row("a base failure on every list reports every refusal", linux, gpu, &["cuda", "migraphx"])
        },
    ];
    let cpu_alone = [ProviderPlatform::MacOs, ProviderPlatform::Windows, linux].map(|platform| Row {
        expected: Ok(("cpu", vec!["cpu"])),
        applied: &["cpu"],
        committed: &["cpu"],
        ..row("cpu alone", platform, cpu, &["cpu"])
    });
    for row in rows.into_iter().chain(cpu_alone) {
        let label = &format!("{} on {:?}", row.label, row.platform);
        let described = describe_provider_lists(row.platform, row.unit, Some("/tmp/cache"), &BTreeMap::new()).expect(label);
        let carries = |d: &crate::provider_description::ProviderDescription| Ok(row.carried.contains(&d.name()));
        let lists = resolved_lists(described, |d| resolve_entry(d, row.platform, row.unit, None, &carries)).expect(label);
        let base_calls = Cell::new(0);
        let applied = RefCell::new(Vec::new());
        let committed = RefCell::new(Vec::new());
        let opened = open_rung(
            row.unit,
            rung_providers_for(row.unit, lists),
            || {
                base_calls.set(base_calls.get() + 1);
                match row.base_refusals.iter().find(|(call, _, _)| *call == base_calls.get()) {
                    Some((_, class, error)) => Err((*class, error.to_string())),
                    None => Ok(StandInSessionBuilder::default()),
                }
            },
            |mut builder: StandInSessionBuilder, list| {
                applied.borrow_mut().push(list.name);
                if let Some((_, error)) = row.apply_refusals.iter().find(|(name, _)| *name == list.name) {
                    return Err(error.clone());
                }
                builder.applied.push(list.name);
                Ok(builder)
            },
            |builder: StandInSessionBuilder| {
                let list = builder.applied.last().copied().unwrap_or_default();
                committed.borrow_mut().push(list);
                match row.commit_refusals.iter().find(|(name, _, _)| *name == list) {
                    Some((_, class, error)) => Err((*class, error.to_string())),
                    None => Ok(builder.applied),
                }
            },
        )
        .map(|opened| (opened.placement, opened.session));
        assert_eq!(opened, row.expected, "{label}");
        assert_eq!(base_calls.get(), row.base_calls, "{label}");
        assert_eq!(applied.into_inner(), row.applied, "{label}");
        assert_eq!(committed.into_inner(), row.committed, "{label}");
    }
}
