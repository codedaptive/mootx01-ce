// codechi:test rit
use super::*;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::estate_preference_table::EstatePreferenceTable;
use genius_locus_kit_migrations::PreferenceTableMigrationError;
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;

fn current_format_storage(record: &EstateRecord) -> std::sync::Arc<dyn persistence_kit::Storage> {
    let storage: std::sync::Arc<dyn persistence_kit::Storage> = std::sync::Arc::new(
        persistence_kit::sqlite::SqliteStorage::new(persistence_kit::EstateConfiguration::new(uuid::Uuid::new_v4(),
            persistence_kit::BackendConfiguration::Sqlite {
                path: record.database_path().display().to_string(), busy_timeout_secs: 5.0 })).unwrap());
    EstateFormatStore::new(std::sync::Arc::clone(&storage)).stamp(EstateFormatVersion::CURRENT, 1_700_000_000_123).unwrap();
    storage
}

#[test]
fn basis_table_absence_is_no_work_but_a_broken_estate_keeps_its_storage_cause() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("estate.sqlite");
    let config = persistence_kit::EstateConfiguration::new(uuid::Uuid::new_v4(),
        persistence_kit::BackendConfiguration::Sqlite { path: path.display().to_string(), busy_timeout_secs: 5.0 });
    drop(persistence_kit::sqlite::SqliteStorage::new(config).unwrap());
    assert!(stale_format_basis_providers(&path).unwrap().is_empty());
    let broken = dir.path().join("broken").join("estate.sqlite");
    unopenable_estate::write_unopenable_estate(&broken);
    let StepCause::Owner { cause, .. } = stale_format_basis_providers(&broken).unwrap_err()
        else { panic!("storage cause was erased") };
    assert!(cause.as_ref().as_any().is::<persistence_kit::StorageError>());
}

#[test]
fn preference_catalog_failures_keep_the_original_cause_and_the_shared_keys() {
    let admission = mint_schema_upgrade_admission();
    let root = tempfile::tempdir().unwrap();
    let record = EstateRecord::with("fixture", root.path(), EstateRecordKind::Registered,
        genius_locus_kit::EstateBackend::Sqlite);
    run_preference_table_migration_in(&record, &admission, 1_700_000_000_123, root.path(), &|| panic!("no work needs no catalog")).unwrap();
    drop(crate::commands::preference::open_estate(&record.database_path()).unwrap());
    drop(current_format_storage(&record));
    let contents = br#"{"recall":{"effort":"high"}}"#;
    std::fs::write(root.path().join("config.json"), contents).unwrap();
    let failure = run_preference_table_migration_in(&record, &admission, 1_700_000_000_123, root.path(), &|| {
        Err(StepCause::owner_debug(InjectedCause("catalog-fault-7f3a")))
    }).unwrap_err();
    let StepCause::Owner { cause, .. } = failure else { panic!("catalog cause erased") };
    assert_eq!(cause.as_ref().as_any().downcast_ref::<InjectedCause>(), Some(&InjectedCause("catalog-fault-7f3a")));
    assert_eq!(std::fs::read(root.path().join("config.json")).unwrap(), contents);
}

#[test]
fn a_shared_preference_read_error_is_not_empty_success_or_permission_to_remove_keys() {
    let root = tempfile::tempdir().unwrap();
    let record = EstateRecord::with("fixture", root.path(), EstateRecordKind::Registered,
        genius_locus_kit::EstateBackend::Sqlite);
    let table = EstatePreferenceTable::new(current_format_storage(&record));
    let contents = b"{broken settings";
    std::fs::write(root.path().join("config.json"), contents).unwrap();
    let failure = import_into_other_registered_estates(
        &record, &table, Some(&[record.clone()]), root.path(), &mint_schema_upgrade_admission(), 0).unwrap_err();
    let StepCause::Owner { cause, .. } = &failure else { panic!("the settings read's cause was erased: {failure:?}") };
    assert_eq!(cause.as_ref().as_any().downcast_ref::<PreferenceTableMigrationError>(),
        Some(&PreferenceTableMigrationError::NotAnObject));
    assert_eq!(std::fs::read(root.path().join("config.json")).unwrap(), contents);
}

#[test]
fn child_failure_never_falls_back_but_unlaunchable_does() {
    let failed = std::process::Command::new("/usr/bin/false").status().unwrap();
    let result = after_reexec(ReexecOutcome::ChildFailed(failed), || panic!("must not retry old image"));
    let UpgradeFailure::EstateStep { step, cause } = result.unwrap_err() else { panic!("child failure lost") };
    assert_eq!(step, EstateStep::ChildConvergence);
    let StepCause::Owner { cause, .. } = cause else { panic!("exit status erased") };
    assert_eq!(cause.as_ref().as_any().downcast_ref::<std::process::ExitStatus>(), Some(&failed));
    let mut fallback = false;
    after_reexec(ReexecOutcome::Unlaunchable(StepCause::owner_display(std::io::Error::from(std::io::ErrorKind::NotFound))), || {
        fallback = true; Ok(())
    }).unwrap();
    assert!(fallback);
    let failure = after_reexec(ReexecOutcome::Unlaunchable(StepCause::owner_display(
        std::io::Error::from(std::io::ErrorKind::NotFound))), || {
        Err(UpgradeFailure::EstateStep { step: EstateStep::FactSourceRegradeRepair,
            cause: StepCause::owner_debug(InjectedCause("estate-fault-7f3a")) })
    }).unwrap_err();
    assert_injected(failure, EstateStep::FactSourceRegradeRepair);
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        let status = std::process::ExitStatus::from_raw(9);
        let failure = after_reexec(ReexecOutcome::ChildFailed(status), || panic!("signal is not a launch failure")).unwrap_err();
        let UpgradeFailure::EstateStep { step, cause } = failure else { panic!("signalled child failure lost") };
        assert_eq!(step, EstateStep::ChildConvergence);
        let StepCause::Owner { cause, .. } = cause else { panic!("signal status erased") };
        assert_eq!(cause.as_ref().as_any().downcast_ref::<std::process::ExitStatus>().unwrap().signal(), Some(9));
    }
    after_reexec(ReexecOutcome::Converged, || panic!("success must not retry")).unwrap();
    assert!(matches!(reexec_convergence(std::path::Path::new("/usr/bin/true"), None, true, false, std::path::Path::new("/tmp")), ReexecOutcome::Converged));
    assert!(matches!(reexec_convergence(std::path::Path::new("/usr/bin/false"), None, true, false, std::path::Path::new("/tmp")), ReexecOutcome::ChildFailed(_)));
    assert!(matches!(reexec_convergence(std::path::Path::new("/nonexistent/upgrade-result-fixture"), None, true, false, std::path::Path::new("/tmp")), ReexecOutcome::Unlaunchable(_)));
}

/// The route-boundary steps (the quiesce hold, the child convergence and
/// the owner-only pass that runs before the route) name failures of the
/// route itself, not conversions. Neither route array holds them, and the
/// real dispatcher refuses them closed, touching no estate, if one is ever
/// handed to it.
#[test]
fn the_dispatcher_refuses_the_route_boundary_steps_closed() {
    let root = tempfile::tempdir().unwrap();
    let record = EstateRecord::with("fixture", root.path(), EstateRecordKind::Registered,
        genius_locus_kit::EstateBackend::Sqlite);
    for step in [EstateStep::EstateQuiesce, EstateStep::ChildConvergence, EstateStep::OwnerOnlyPrivateFiles] {
        assert!(!ESTATE_ONLY_STEPS.contains(&step) && !CONVERGENCE_STEPS.contains(&step));
        let cause = execute_estate_step(&record, step, 1_700_000_000_123).unwrap_err();
        assert!(matches!(&cause, StepCause::Refused(StepRefusal::Invariant(reason))
            if reason == "route boundary is not an estate conversion callback"), "{step:?}: {cause:?}");
    }
    assert!(std::fs::read_dir(root.path()).unwrap().next().is_none(), "nothing is written for the estate");
}

#[test]
fn the_rerun_advice_follows_whether_a_rerun_can_clear_the_failure() {
    let failure = |cause| UpgradeFailure::EstateStep { step: EstateStep::Schema, cause }.to_string();
    let posture = UpgradeFailure::EstateStep {
        step: EstateStep::RefreshManifest,
        cause: StepCause::Refused(StepRefusal::PostureRefused(
            genius_locus_kit::EstatePostureMismatch::EncryptedDeclaredOnTransientEstate,
        )),
    };
    assert_eq!(posture.to_string(),
        "upgrade estate step refresh-manifest failed: the estate's manifest declares an encrypted estate, but the estate is transient: a transient estate carries no key and is never encrypted. Nothing was created or written: open it as a registered estate.");
    let unsupported = failure(StepCause::Refused(StepRefusal::UnsupportedSchema { found: 26 }));
    assert!(unsupported.starts_with("upgrade estate step schema failed: refused: this estate is at LocusKit schema 26.\n"));
    assert!(unsupported.ends_with("a newer estate needs a newer build."), "{unsupported}");
    assert_eq!(failure(StepCause::Refused(StepRefusal::SchemaVersionMismatch { expected: 23, found: 22 })),
        "upgrade estate step schema failed: expected LocusKit schema 23 after the hop, found 22. Run `mootx01 upgrade` to retry.");
    assert_eq!(failure(StepCause::Refused(StepRefusal::Quiesce)),
        "upgrade estate step schema failed: the resident daemon could not be quiesced. Run `mootx01 upgrade` to retry.");
    assert_eq!(failure(StepCause::owner_text("Owner fixture", "owner-text-7f3a".into())),
        "upgrade estate step schema failed: opaque owner text (Owner fixture): owner-text-7f3a. Run `mootx01 upgrade` to retry.");
}

/// S-513: the not-an-estate refusal renders the contract's exact text, the
/// same bytes as the Swift port, and a rerun cannot clear it, so no rerun
/// advice follows it.
#[test]
fn not_an_estate_refusal_displays_contract_text() {
    let text = "refused: this database is not empty but holds no tables, so it is not a mootx01 estate; nothing was changed";
    assert_eq!(StepRefusal::NotAnEstate.to_string(), text);
    let cause = StepCause::Refused(StepRefusal::NotAnEstate);
    assert!(!cause.rerun_can_clear());
    assert_eq!(UpgradeFailure::EstateStep { step: EstateStep::Schema, cause }.to_string(),
        format!("upgrade estate step schema failed: {text}"));
}
