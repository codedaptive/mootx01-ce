// codechi:test zit
use std::path::PathBuf;

use super::ready_plugin_path;
use crate::ep_ready_state::EpReadyState;
use crate::test_setup::StandInCatalog;

#[test]
fn ready_plugin_path_returns_a_path_only_for_a_ready_provider_and_never_installs() {
    let rows: [(&str, Option<EpReadyState>, Option<i32>, Option<&str>); 5] = [
        ("ready", Some(EpReadyState::Ready), None, Some("/plugins/onnxruntime_providers_openvino.dll")),
        ("not ready", Some(EpReadyState::NotReady), None, None),
        ("not present", Some(EpReadyState::NotPresent), None, None),
        ("absent", None, None, None),
        ("ready state fails", Some(EpReadyState::Ready), Some(-2147467259), None),
    ];
    for (label, state, ready_state_failure, expected) in rows {
        let states: Vec<(&str, EpReadyState)> = state.map(|state| ("OpenVINOExecutionProvider", state)).into_iter().collect();
        let catalog = StandInCatalog::new(
            &states,
            &[("OpenVINOExecutionProvider", "/plugins/onnxruntime_providers_openvino.dll")],
            Ok(Some(())),
            ready_state_failure,
        );
        assert_eq!(ready_plugin_path(&catalog, "OpenVINOExecutionProvider"), expected.map(PathBuf::from), "{label}");
        assert_eq!(catalog.ensure_calls.get(), 0, "{label}");
    }
}
