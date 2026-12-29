// codechi:test zit
use super::*;
use crate::RuntimeFailure;

#[test]
fn host_error_for_walk_maps_each_ending() {
    let rows: Vec<(&str, Box<dyn FnOnce() -> ModelHostError>, ModelHostError)> = vec![
        ("no rung keeps the walk's reasons", Box::new(|| host_error_for_walk(
            WalkFailure::<&str>::NoRung("neural-engine: compiled entry missing; not compiled at use; cpu: no cpu".into()),
            |_| ModelHostError::Failed("refused".into()))),
            ModelHostError::Failed("neural-engine: compiled entry missing; not compiled at use; cpu: no cpu".into())),
        ("failed runtime failure is its name", Box::new(|| host_error_for_walk(
            WalkFailure::Failed(RuntimeFailure::AssetMismatch),
            |_| ModelHostError::Failed("refused".into()))),
            ModelHostError::Failed("assetMismatch".into())),
        ("failed text is kept", Box::new(|| host_error_for_walk(
            WalkFailure::Failed("bad graph"),
            |_| ModelHostError::Failed("refused".into()))),
            ModelHostError::Failed("bad graph".into())),
        ("refused follows the caller's rule", Box::new(|| host_error_for_walk(
            WalkFailure::<&str>::Refused("plan refused".into()),
            |reason| ModelHostError::EngineRefused { model: "m".into(), reason })),
            ModelHostError::EngineRefused { model: "m".into(), reason: "plan refused".into() }),
    ];
    let mut failures = 0;
    for (name, run, expected) in rows {
        let checked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            assert_eq!(run(), expected, "{name}");
        }));
        failures += usize::from(checked.is_err());
    }
    assert_eq!(failures, 0, "host error mapping rows failed");
}
