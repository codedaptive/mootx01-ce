use super::*;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct InjectedCause(pub(super) &'static str);

#[derive(Default)]
pub(super) struct InstallRecorder(pub(super) RefCell<Vec<&'static str>>);

impl crate::commands::install_convergence::Steps for InstallRecorder {
    fn seed_settings(&self) { self.0.borrow_mut().push("settings"); }
    fn required_models(&self) -> bool { self.0.borrow_mut().push("required-models"); false }
    fn plugin_packages(&self, _: &[String]) { self.0.borrow_mut().push("plugins"); }
    fn permission_tiers(&self) { self.0.borrow_mut().push("permissions"); }
    fn restart_agents(&self) { self.0.borrow_mut().push("restart"); }
}

/// A running resident that records each control call on the timeline the
/// estate steps append to, so a test reads the order directly.
#[derive(Default)]
pub(super) struct RecordingDaemon(pub(super) RefCell<Vec<&'static str>>);

impl DaemonControl for RecordingDaemon {
    fn is_running(&self) -> bool { true }
    fn stop(&self) -> bool { self.0.borrow_mut().push("stop"); true }
    fn start(&self) -> bool { self.0.borrow_mut().push("start"); true }
}

pub(super) fn steps(route: EstateRoute) -> Vec<EstateStep> {
    match route {
        EstateRoute::EstateOnly => ESTATE_ONLY_STEPS.to_vec(),
        EstateRoute::Convergence => {
            let mut steps = CONVERGENCE_STEPS.to_vec();
            steps.push(EstateStep::CorpusCountsMigration);
            steps
        }
    }
}

pub(super) fn assert_injected(failure: UpgradeFailure, expected: EstateStep) {
    let diagnostic = failure.to_string();
    assert!(diagnostic.starts_with(&format!("upgrade estate step {} failed: ", expected.id())));
    assert!(diagnostic.ends_with("Run `mootx01 upgrade` to retry."));
    let UpgradeFailure::EstateStep { step, cause } = failure else { panic!("expected {expected:?} failure") };
    assert_eq!(step, expected);
    let StepCause::Owner { cause, rendered } = cause else { panic!("typed cause lost") };
    assert_eq!(cause.as_ref().as_any().downcast_ref::<InjectedCause>(), Some(&InjectedCause("estate-fault-7f3a")));
    assert!(rendered.contains("estate-fault-7f3a"));
}

/// Runs the real convergence route and hold with a fake running daemon and
/// injected steps, failing `failing` with a typed owner cause. Returns the
/// failure, the daemon/step timeline, and the install recorder.
pub(super) fn converge_refusing(failing: EstateStep) -> (UpgradeFailure, Vec<&'static str>, InstallRecorder) {
    let daemon = RecordingDaemon::default();
    let recorder = InstallRecorder::default();
    let failure = run_converging_route(&install_options(false), &recorder,
        |work| hold_resident_serving(true, None, &daemon, || work()),
        &mut |step: EstateStep| {
            daemon.0.borrow_mut().push(step.id());
            if step == failing { Err(StepCause::owner_debug(InjectedCause("estate-fault-7f3a"))) } else { Ok(()) }
        }).unwrap_err();
    (failure, daemon.0.into_inner(), recorder)
}
