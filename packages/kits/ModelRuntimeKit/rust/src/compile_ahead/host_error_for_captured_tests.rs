// codechi:test zit
use super::{host_error_for_captured, Captured, Waiting};
use crate::{ModelHostError, ModelLoadState, RuntimeFailure};

#[test]
fn host_error_for_captured_maps_each_capture() {
    let waiting = Some(Waiting { model: "m".into(), reason: "compiling".into() });
    let rows: Vec<(&str, Captured, RuntimeFailure, ModelHostError)> = vec![
        ("waiting wins over no rung and the lost failure",
         Captured { waiting, no_rung: Some("no rung".into()), ..Default::default() }, RuntimeFailure::UnavailableBackend,
         ModelHostError::Unavailable { model: "pkg".into(), state: ModelLoadState::Waiting, reason: Some("compiling".into()) }),
        ("no rung on an unavailable backend gives its reasons",
         Captured { no_rung: Some("ane: refused; gpu: barred".into()), ..Default::default() }, RuntimeFailure::UnavailableBackend,
         ModelHostError::Failed("ane: refused; gpu: barred".into())),
        ("no rung on another failure goes to the closure",
         Captured { no_rung: Some("no rung".into()), ..Default::default() }, RuntimeFailure::AssetMismatch,
         ModelHostError::Failed("closure assetMismatch".into())),
        ("nothing captured goes to the closure",
         Captured::default(), RuntimeFailure::UnavailableBackend,
         ModelHostError::Failed("closure unavailableBackend".into())),
    ];
    let mut failures = 0;
    for (name, captured, lost, expected) in rows {
        let checked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let error = host_error_for_captured("pkg", captured, lost, |l| ModelHostError::Failed(format!("closure {l}")));
            assert_eq!(error, expected, "{name}");
        }));
        failures += usize::from(checked.is_err());
    }
    assert_eq!(failures, 0, "captured mapping rows failed");
}
