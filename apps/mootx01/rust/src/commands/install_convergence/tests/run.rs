// codechi:test rit
use super::super::*;
use super::support::*;

#[test]
fn upgrade_runs_the_install_routine_with_plugin_convergence_and_restart_after_the_estate_steps() {
    let recorder = Recorder::default();
    let converged = run(&super::super::super::upgrade::install_options(false), &recorder, || {
        recorder.steps.borrow_mut().push(Step::EstateSteps);
        true
    });
    assert!(converged);
    assert_eq!(*recorder.steps.borrow(), vec![Step::SettingsDefaults, Step::RequiredModels, Step::PluginPackages,
        Step::PermissionTiers, Step::EstateSteps, Step::AgentsRestart]);
}

#[test]
fn no_restart_and_a_failed_estate_hook_skip_the_restart() {
    let quiet = Recorder::default();
    run(&super::super::super::upgrade::install_options(true), &quiet, || true);
    assert_eq!(*quiet.steps.borrow(), vec![Step::SettingsDefaults, Step::RequiredModels, Step::PluginPackages, Step::PermissionTiers]);
    let failed = Recorder::default();
    assert!(!run(&super::super::super::upgrade::install_options(false), &failed, || false));
    assert!(!failed.steps.borrow().contains(&Step::AgentsRestart));
}

#[test]
fn install_options_reach_the_steps() {
    let recorder = Recorder::default();
    let options = Options { restart_agents: false, migrate_permissions: false, skip_plugin_hosts: vec!["claude-code".into()] };
    run(&options, &recorder, || true);
    assert_eq!(*recorder.steps.borrow(), vec![Step::SettingsDefaults, Step::RequiredModels, Step::PluginPackages]);
    assert_eq!(*recorder.skipped.borrow(), vec!["claude-code".to_string()]);
}
