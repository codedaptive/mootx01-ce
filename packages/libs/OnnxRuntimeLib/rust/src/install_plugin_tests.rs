// codechi:test zit
use std::path::PathBuf;

use super::install_plugin;
use crate::ep_ready_state::EpReadyState;
use crate::provider_install::ProviderInstall;
use crate::test_setup::StandInCatalog;

const QNN_PATH: &str = "/plugins/onnxruntime_providers_qnn.dll";

#[test]
fn install_plugin_installs_only_a_provider_that_is_not_ready() {
    let rows: [(&str, Option<EpReadyState>, Result<Option<()>, i32>, Option<i32>, bool, ProviderInstall, usize); 9] = [
        ("absent", None, Ok(Some(())), None, true, ProviderInstall::Absent, 0),
        ("ready", Some(EpReadyState::Ready), Ok(Some(())), None, true, ProviderInstall::Ready(PathBuf::from(QNN_PATH)), 0),
        ("ready without a path", Some(EpReadyState::Ready), Ok(Some(())), None, false, ProviderInstall::NotReady, 0),
        ("not ready, installed", Some(EpReadyState::NotReady), Ok(Some(())), None, true, ProviderInstall::Ready(PathBuf::from(QNN_PATH)), 1),
        ("not present, installed", Some(EpReadyState::NotPresent), Ok(Some(())), None, true, ProviderInstall::Ready(PathBuf::from(QNN_PATH)), 1),
        ("install refused", Some(EpReadyState::NotReady), Err(-2147024894), None, true, ProviderInstall::Failed(-2147024894), 1),
        ("gone at install", Some(EpReadyState::NotReady), Ok(None), None, true, ProviderInstall::Absent, 1),
        ("installed without a path", Some(EpReadyState::NotPresent), Ok(Some(())), None, false, ProviderInstall::NotReady, 1),
        ("ready state fails", Some(EpReadyState::NotReady), Ok(Some(())), Some(-2147467259), true, ProviderInstall::Failed(-2147467259), 0),
    ];
    for (label, state, ensure_answer, ready_state_failure, has_path, expected, ensure_calls) in rows {
        let states: Vec<(&str, EpReadyState)> = state.map(|state| ("QNNExecutionProvider", state)).into_iter().collect();
        let paths: Vec<(&str, &str)> = has_path.then_some(("QNNExecutionProvider", QNN_PATH)).into_iter().collect();
        let catalog = StandInCatalog::new(&states, &paths, ensure_answer, ready_state_failure);
        assert_eq!(install_plugin(&catalog, "QNNExecutionProvider"), expected, "{label}");
        assert_eq!(catalog.ensure_calls.get(), ensure_calls, "{label}");
    }
}
