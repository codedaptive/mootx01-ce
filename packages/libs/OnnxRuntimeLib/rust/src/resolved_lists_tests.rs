// codechi:test zit
use std::collections::BTreeMap;

use super::resolved_lists;
use crate::dispatch_provider::dispatch_provider;
use crate::provider_description::ProviderDescription;
use crate::{OnnxRuntimeError, ProviderEntry};

type Carries = Box<dyn Fn(&ProviderDescription) -> Result<bool, OnnxRuntimeError>>;

#[test]
fn unresolved_lists_are_skipped_in_order_and_the_first_error_stops() {
    let windows_npu = || {
        vec![
            ProviderDescription::VitisAi { options: BTreeMap::new() },
            ProviderDescription::Qnn,
            ProviderDescription::OpenVinoNpu,
        ]
    };
    let status = |message: &str| OnnxRuntimeError::OrtStatus { message: message.to_string() };
    let rows: [(&str, Carries, Result<Vec<&str>, OnnxRuntimeError>); 4] = [
        (
            "qnn and openvino",
            Box::new(|d| Ok(matches!(d, ProviderDescription::Qnn | ProviderDescription::OpenVinoNpu))),
            Ok(vec!["qnn", "openvino"]),
        ),
        ("nothing", Box::new(|_| Ok(false)), Ok(vec![])),
        ("everything", Box::new(|_| Ok(true)), Ok(vec!["vitisai", "qnn", "openvino"])),
        (
            "qnn fails first",
            Box::new(move |d| match d {
                ProviderDescription::Qnn => Err(status("providers unavailable")),
                ProviderDescription::OpenVinoNpu => Err(status("openvino unavailable")),
                _ => Ok(true),
            }),
            Err(status("providers unavailable")),
        ),
    ];
    for (label, carries, expected) in rows {
        let lists = resolved_lists(windows_npu(), |d| Ok(carries(d)?.then(|| ProviderEntry::BuiltIn(dispatch_provider(d)))));
        let names = lists.map(|lists| lists.iter().map(|list| list.name).collect::<Vec<_>>());
        assert_eq!(names, expected, "{label}");
    }
}
