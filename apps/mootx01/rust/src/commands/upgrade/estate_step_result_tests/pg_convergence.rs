// codechi:test rit
use super::*;

#[test]
fn convergence_runs_pg_storage_layout_before_preferences() {
    for resident_serves in [true, false] {
        let daemon = RecordingDaemon::default();
        let recorder = InstallRecorder::default();
        run_converging_route(&install_options(false), &recorder,
            |work| hold_resident_serving(resident_serves, None, &daemon, || work()),
            &mut |step: EstateStep| { daemon.0.borrow_mut().push(step.id()); Ok(()) })
            .unwrap();
        let timeline = daemon.0.borrow().clone();
        let at = timeline.iter().position(|id| *id == "refresh-manifest").unwrap();
        assert_eq!(&timeline[at..at + 3], &["refresh-manifest", "pg-storage-layout", "preference-table-migration"], "resident serving: {resident_serves}");
        let (corpus, held) = timeline.split_last().unwrap();
        assert_eq!(*corpus, "corpus-counts-migration", "corpus counts runs after the hold");
        let restores: Vec<&str> = held.iter().copied().filter(|id| matches!(*id, "stop" | "start")).collect();
        assert_eq!(restores, if resident_serves { vec!["stop", "start"] } else { Vec::new() });
        if resident_serves {
            assert_eq!((held.first(), held.last()), (Some(&"stop"), Some(&"start")));
        }
        assert!(recorder.0.borrow().contains(&"restart"), "a successful convergence restarts normally");
    }
}

#[test]
fn convergence_pg_storage_layout_failure_restores_and_stops_later_work() {
    let (failure, timeline, recorder) = converge_refusing(EstateStep::PgStorageLayout);
    assert_injected(failure, EstateStep::PgStorageLayout);
    assert_eq!(timeline, ["stop", "schema", "matrix-records", "retire-legacy-encryption-opt-out",
        "refresh-manifest", "pg-storage-layout", "start"]);
    assert!(!recorder.0.borrow().contains(&"restart"));
}
