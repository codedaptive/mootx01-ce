// codechi:test zit
use std::collections::BTreeMap;
use std::path::PathBuf;

use super::resolve_entry;
use crate::dispatch_provider::dispatch_provider;
use crate::ep_ready_state::EpReadyState;
use crate::provider_catalog::ProviderCatalog;
use crate::provider_description::ProviderDescription;
use crate::provider_platform::ProviderPlatform;
use crate::test_setup::StandInCatalog;
use crate::{ComputeUnit, OnnxRuntimeError, ProviderEntry, WinMlPlugin};

enum Expected {
    Skipped,
    BuiltIn,
    Plugin(WinMlPlugin),
    Failed(OnnxRuntimeError),
}

#[test]
fn windows_npu_providers_come_only_from_the_ready_catalog_others_from_the_library() {
    let vitis_options = BTreeMap::from([("config_file".to_string(), "/cache/vaip_config.json".to_string())]);
    let vitis_ai = || ProviderDescription::VitisAi { options: vitis_options.clone() };
    let unavailable = || OnnxRuntimeError::OrtStatus { message: "providers unavailable".to_string() };
    let rows = [
        (
            "windows vitisai ready",
            ProviderPlatform::Windows,
            vitis_ai(),
            Some(EpReadyState::Ready),
            true,
            Ok(true),
            Expected::Plugin(WinMlPlugin {
                name: "VitisAIExecutionProvider",
                library_path: PathBuf::from("/plugins/onnxruntime_providers_vitisai.dll"),
                unit: ComputeUnit::NeuralEngine,
                options: vitis_options.clone(),
            }),
        ),
        ("windows vitisai not present", ProviderPlatform::Windows, vitis_ai(), Some(EpReadyState::NotPresent), true, Ok(false), Expected::Skipped),
        ("windows vitisai not ready", ProviderPlatform::Windows, vitis_ai(), Some(EpReadyState::NotReady), true, Ok(false), Expected::Skipped),
        ("windows vitisai not ready, carried", ProviderPlatform::Windows, vitis_ai(), Some(EpReadyState::NotReady), true, Ok(true), Expected::Skipped),
        ("windows without a catalog", ProviderPlatform::Windows, vitis_ai(), Some(EpReadyState::Ready), false, Ok(true), Expected::Skipped),
        ("windows vitisai, providers unavailable", ProviderPlatform::Windows, vitis_ai(), None, true, Err(unavailable()), Expected::Skipped),
        ("linux vitisai ready in the catalog", ProviderPlatform::Linux, vitis_ai(), Some(EpReadyState::Ready), true, Ok(true), Expected::BuiltIn),
        ("linux vitisai not carried", ProviderPlatform::Linux, vitis_ai(), Some(EpReadyState::Ready), true, Ok(false), Expected::Skipped),
        ("linux vitisai, providers unavailable", ProviderPlatform::Linux, vitis_ai(), None, false, Err(unavailable()), Expected::Failed(unavailable())),
        ("windows directml", ProviderPlatform::Windows, ProviderDescription::DirectMl, Some(EpReadyState::Ready), true, Ok(true), Expected::BuiltIn),
    ];
    for (label, platform, description, state, with_catalog, carried, expected) in rows {
        let states: Vec<(&str, EpReadyState)> = state.map(|state| ("VitisAIExecutionProvider", state)).into_iter().collect();
        let stand_in = StandInCatalog::new(
            &states,
            &[("VitisAIExecutionProvider", "/plugins/onnxruntime_providers_vitisai.dll")],
            Ok(Some(())),
            None,
        );
        let catalog: Option<&dyn ProviderCatalog> = if with_catalog { Some(&stand_in) } else { None };
        let entry = resolve_entry(&description, platform, ComputeUnit::NeuralEngine, catalog, &|_| carried.clone());
        match (entry, expected) {
            (Ok(None), Expected::Skipped) => {}
            (Ok(Some(ProviderEntry::BuiltIn(dispatch))), Expected::BuiltIn) => {
                assert_eq!(format!("{dispatch:?}"), format!("{:?}", dispatch_provider(&description)), "{label}")
            }
            (Ok(Some(ProviderEntry::WinMlPlugin(plugin))), Expected::Plugin(wanted)) => assert_eq!(plugin, wanted, "{label}"),
            (Err(error), Expected::Failed(wanted)) => assert_eq!(error, wanted, "{label}"),
            (entry, _) => panic!("{label}: unexpected {entry:?}"),
        }
        assert_eq!(stand_in.ensure_calls.get(), 0, "{label}");
    }
}
