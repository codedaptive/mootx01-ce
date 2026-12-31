// codechi:test rit
use super::*;

#[test]
fn every_estate_route_fails_fast_with_the_original_typed_cause() {
    for route in [EstateRoute::EstateOnly, EstateRoute::Convergence] {
        let ordered = steps(route);
        for (index, &failing) in ordered.iter().enumerate() {
            if route == EstateRoute::Convergence && failing == EstateStep::ModelPackagesInstall { continue; }
            let recorder = InstallRecorder::default();
            let mut visited = Vec::new();
            let mut execute = |step| {
                visited.push(step);
                if step == failing { Err(StepCause::owner_debug(InjectedCause("estate-fault-7f3a"))) }
                else { Ok(()) }
            };
            let result = match route {
                EstateRoute::EstateOnly => run_estate_route(route, |work| Some(work()), &mut execute),
                EstateRoute::Convergence => run_converging_route(&install_options(false), &recorder,
                    |work| Some(work()), &mut execute),
            };
            assert_injected(result.unwrap_err(), failing);
            assert_eq!(visited, ordered[..=index]);
            assert!(!recorder.0.borrow().contains(&"restart"));
        }
    }
}

#[test]
fn success_and_no_work_allow_restart_but_quiesce_none_never_does() {
    let recorder = InstallRecorder::default();
    let mut visited = Vec::new();
    run_converging_route(&install_options(false), &recorder, |work| Some(work()), &mut |step| {
        visited.push(step); Ok(())
    }).unwrap();
    assert_eq!(visited, steps(EstateRoute::Convergence));
    assert!(recorder.0.borrow().contains(&"restart"), "required-model refusal remains nonfatal");
    for route in [EstateRoute::EstateOnly, EstateRoute::Convergence] {
        let recorder = InstallRecorder::default();
        let mut execute = |_| -> StepResult { panic!("quiesce refusal must run nothing") };
        let failure = match route {
            EstateRoute::EstateOnly => run_estate_route(route, |_| None, &mut execute),
            EstateRoute::Convergence => run_converging_route(&install_options(false), &recorder, |_| None, &mut execute),
        }.unwrap_err();
        assert!(matches!(failure, UpgradeFailure::EstateStep { step: EstateStep::EstateQuiesce,
            cause: StepCause::Refused(StepRefusal::Quiesce) }));
        assert!(!recorder.0.borrow().contains(&"restart"));
    }
}

#[test]
fn stats_store_upgrade_restart_after_stats_failure() {
    use super::super::stats_store_upgrade_routes::StatsStoreUpgradeRoutes;
    use crate::commands::upgrade_agents_hold::UpgradeAgentsHold;
    use std::rc::Rc;

    for (held, no_restart, corpus_fails, expected) in [
        (false, false, false, &["stats", "corpus", "restart"][..]),
        (true, false, false, &["stats", "corpus", "hold-restart"]),
        (false, true, false, &["stats", "corpus"]),
        (false, false, true, &["stats", "corpus"]),
    ] {
        let recorder = Rc::new(InstallRecorder::default());
        let restart = Rc::clone(&recorder);
        let hold = held.then(|| UpgradeAgentsHold {
            label: "daemon".into(), stop_daemon: Box::new(|| true),
            restart: Box::new(move || restart.0.borrow_mut().push("hold-restart")),
        });
        let code = StatsStoreUpgradeRoutes::already_current(hold, no_restart, |skip_restart| {
            let result = run_converging_route(&install_options(skip_restart), recorder.as_ref(),
                |work| stats_store_upgrade::stats_store_upgrade(
                    || { recorder.0.borrow_mut().push("stats"); false }, || Some(work())),
                &mut |step| {
                    if step != EstateStep::CorpusCountsMigration { return Ok(()); }
                    recorder.0.borrow_mut().push("corpus");
                    if corpus_fails { Err(StepCause::refused("corpus fault")) } else { Ok(()) }
                });
            assert!(matches!((&result, corpus_fails), (Err(UpgradeFailure::StatsStore), false) |
                (Err(UpgradeFailure::EstateStep { step: EstateStep::CorpusCountsMigration, .. }), true)));
            result
        });
        assert_eq!(code, ExitCode::FAILURE);
        let events = recorder.0.borrow();
        assert_eq!(events.iter().copied().filter(|e| matches!(*e, "stats" | "corpus" | "restart" | "hold-restart")).collect::<Vec<_>>(), expected);
    }
}

#[test]
fn schema_refusal_is_fatal_and_converging_model_policy_is_unchanged() {
    let recorder = InstallRecorder::default();
    let mut visited = Vec::new();
    let failure = run_converging_route(&install_options(false), &recorder, |work| Some(work()), &mut |step| {
        visited.push(step);
        Err(StepCause::refused("unsupported schema sentinel"))
    }).unwrap_err();
    assert!(matches!(failure, UpgradeFailure::EstateStep { step: EstateStep::Schema,
        cause: StepCause::Refused(StepRefusal::Invariant(ref reason)) } if reason == "unsupported schema sentinel"));
    assert_eq!(visited, vec![EstateStep::Schema]);
    assert!(!recorder.0.borrow().contains(&"restart"));

    let recorder = InstallRecorder::default();
    let held = std::cell::Cell::new(false);
    run_converging_route(&install_options(false), &recorder, |work| {
        held.set(true);
        let result = work();
        held.set(false);
        Some(result)
    }, &mut |step| {
        assert_eq!(held.get(), step != EstateStep::CorpusCountsMigration);
        if step == EstateStep::ModelPackagesInstall { Err(StepCause::refused("nonfatal model routine refusal")) }
        else { Ok(()) }
    }).unwrap();
    assert!(recorder.0.borrow().contains(&"restart"));
}

#[test]
fn owner_causes_keep_non_error_enums_and_boxed_errors_without_send_sync() {
    #[derive(Debug)]
    enum MigrationCause { Refused(std::rc::Rc<str>) }
    let original = std::rc::Rc::<str>::from("migration-cause-sentinel");
    let cause = StepCause::owner_debug(MigrationCause::Refused(original.clone()));
    let StepCause::Owner { cause, rendered } = cause else { panic!("migration cause erased") };
    let Some(MigrationCause::Refused(retained)) = cause.as_ref().as_any().downcast_ref::<MigrationCause>()
        else { panic!("wrong concrete migration cause") };
    assert!(std::rc::Rc::ptr_eq(retained, &original));
    assert!(rendered.contains("migration-cause-sentinel"));
    let boxed: Box<dyn std::error::Error> = Box::new(std::io::Error::new(std::io::ErrorKind::Other, "boxed-cause-sentinel"));
    let cause = StepCause::owner_display(boxed);
    let StepCause::Owner { cause, rendered } = cause else { panic!("boxed cause erased") };
    let boxed = cause.as_ref().as_any().downcast_ref::<Box<dyn std::error::Error>>().unwrap();
    assert_eq!(boxed.downcast_ref::<std::io::Error>().unwrap().kind(), std::io::ErrorKind::Other);
    assert_eq!(rendered, "boxed-cause-sentinel");
}

#[test]
fn route_order_and_membership_remain_pinned() {
    let estate = ["schema", "matrix-records", "retire-legacy-encryption-opt-out", "refresh-manifest",
        "pg-storage-layout", "preference-table-migration", "vault-class-backfill",
        "fact-source-regrade-repair", "search-projection-backfill", "whole-record-vacuum",
        "shared-content-reclaim", "recall-time-convergence", "ssc-facts-backfill", "dense-pooling-convergence",
        "span-encode-backfill", "vector-reclaim", "derivation-quality-rank-backfill", "canonical-payload-convergence",
        "model-packages-install", "template-fact-reprojection"];
    assert_eq!(steps(EstateRoute::EstateOnly).iter().map(|s| s.id()).collect::<Vec<_>>(), estate);
    let mut convergence = estate.to_vec();
    convergence.remove(12);
    convergence.insert(8, "ssc-facts-backfill");
    convergence.push("corpus-counts-migration");
    assert_eq!(steps(EstateRoute::Convergence).iter().map(|s| s.id()).collect::<Vec<_>>(), convergence);
}
