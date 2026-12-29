// codechi:test zit
use std::path::PathBuf;

use super::provider_outcomes;
use crate::ep_ready_state::EpReadyState;
use crate::provider_catalog::ProviderCatalog;
use crate::provider_install::ProviderInstall;
use crate::test_setup::StandInCatalog;

#[test]
fn provider_outcomes_pairs_each_windows_npu_provider_with_its_install() {
    let catalog = StandInCatalog::new(
        &[("VitisAIExecutionProvider", EpReadyState::Ready), ("OpenVINOExecutionProvider", EpReadyState::NotPresent)],
        &[
            ("VitisAIExecutionProvider", "/plugins/onnxruntime_providers_vitisai.dll"),
            ("OpenVINOExecutionProvider", "/plugins/onnxruntime_providers_openvino.dll"),
        ],
        Ok(Some(())),
        None,
    );
    let with_catalog = vec![
        ("VitisAIExecutionProvider", ProviderInstall::Ready(PathBuf::from("/plugins/onnxruntime_providers_vitisai.dll"))),
        ("QNNExecutionProvider", ProviderInstall::Absent),
        ("OpenVINOExecutionProvider", ProviderInstall::Ready(PathBuf::from("/plugins/onnxruntime_providers_openvino.dll"))),
    ];
    let rows: [(&str, Option<&dyn ProviderCatalog>, bool, Vec<(&str, ProviderInstall)>); 3] = [
        (
            "windows without a catalog",
            None,
            true,
            vec![
                ("VitisAIExecutionProvider", ProviderInstall::Absent),
                ("QNNExecutionProvider", ProviderInstall::Absent),
                ("OpenVINOExecutionProvider", ProviderInstall::Absent),
            ],
        ),
        ("elsewhere without a catalog", None, false, vec![]),
        ("with a catalog", Some(&catalog), true, with_catalog),
    ];
    for (label, catalog, windows, expected) in rows {
        assert_eq!(provider_outcomes(catalog, windows), expected, "{label}");
    }
}
