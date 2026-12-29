// codechi:test zit
use super::*;
use crate::RuntimeFailure;

#[test]
fn runtime_failure_for_walk_maps_each_ending() {
    let rows: Vec<(&str, Box<dyn FnOnce() -> RuntimeFailure>, RuntimeFailure)> = vec![
        ("refused", Box::new(|| runtime_failure_for_walk(
            WalkFailure::<&str>::Refused("x".into()), |_| RuntimeFailure::InferenceFailed)),
            RuntimeFailure::ResourceDenied),
        ("no rung", Box::new(|| runtime_failure_for_walk(
            WalkFailure::<&str>::NoRung("x".into()), |_| RuntimeFailure::InferenceFailed)),
            RuntimeFailure::UnavailableBackend),
        ("failed maps to loader value", Box::new(|| runtime_failure_for_walk(
            WalkFailure::Failed("e"), |_| RuntimeFailure::InferenceFailed)),
            RuntimeFailure::InferenceFailed),
        ("failed passes its error", Box::new(|| runtime_failure_for_walk(
            WalkFailure::Failed(RuntimeFailure::AssetMismatch), |error| error)),
            RuntimeFailure::AssetMismatch),
    ];
    let mut failures = 0;
    for (name, run, expected) in rows {
        let checked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            assert_eq!(run(), expected, "{name}");
        }));
        failures += usize::from(checked.is_err());
    }
    assert_eq!(failures, 0, "failure mapping rows failed");
}
