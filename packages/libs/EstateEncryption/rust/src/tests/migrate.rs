// codechi:test zut
//! `migrate` end to end: conversion, the daemon stop and restart around it, and its refusals.

use crate::*;
use super::support::*;
use crate::test_support::make_plaintext_estate;

// ─── migrate: the end-to-end path ─────

#[test]
fn migrate_converts_verifies_swaps_and_reports() {
    let dir = tmp_dir("migrate-ok");
    let estate = make_plaintext_estate(&dir, 20);
    let (daemon, log) = recording_daemon(true, true);

    let (counts, outcome) = migrate(&estate, &KEY, &daemon, &default_trash()).unwrap();

    assert_eq!(counts.drawers, 20);
    // Canonical path now holds ciphertext that opens with the key.
    assert_eq!(detect_estate_file_state(&estate), EstateFileState::Ciphertext);
    assert_eq!(verification_counts(&estate, Some(&KEY)).unwrap().drawers, 20);
    // The daemon was quiesced before the clone and brought back after.
    assert!(outcome.daemon_was_running);
    assert!(outcome.daemon_restarted);
    let seen = log.lock().unwrap().clone();
    assert_eq!(seen.first(), Some(&"is_running"));
    assert!(seen.contains(&"stop"));
    assert_eq!(seen.last(), Some(&"start"));
    // The default seam retains, and the outcome says so rather than implying
    // the original was trashed.
    assert!(outcome.trashed_original_url.is_none());
    let retained = outcome.untrashed_original_path.expect("retained path reported");
    assert_eq!(
        detect_estate_file_state(std::path::Path::new(&retained)),
        EstateFileState::Plaintext
    );
    // No leftover working copy.
    assert!(!sibling(&estate, ".encrypting").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A failed stop aborts before export, preserves the source bytes, and does not
/// restart a daemon that never stopped.
#[test]
fn migrate_refuses_when_the_daemon_will_not_stop_and_changes_nothing() {
    let dir = tmp_dir("migrate-nostop");
    let _cleanup = TestDirectory(dir.clone());
    let estate = make_plaintext_estate(&dir, 20);
    let before = std::fs::read(&estate).unwrap();
    let (daemon, log) = recording_daemon(true, false);

    let err = migrate(&estate, &KEY, &daemon, &default_trash()).unwrap_err();

    assert!(matches!(err, MigrationError::SwapFailed { .. }));
    // Nothing was touched: the estate is still plaintext and complete.
    assert_eq!(detect_estate_file_state(&estate), EstateFileState::Plaintext);
    assert_eq!(verification_counts(&estate, None).unwrap().drawers, 20);
    assert!(!sibling(&estate, ".encrypting").exists());
    assert_eq!(*log.lock().unwrap(), ["is_running", "stop"]);
    assert_eq!(std::fs::read(&estate).unwrap(), before);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A ciphertext retry is refused without changing its bytes, and the daemon
/// stopped for the attempt is restarted.
#[test]
fn migrate_refuses_a_ciphertext_source_and_restarts_the_daemon() {
    let dir = tmp_dir("migrate-ciphertext");
    let _cleanup = TestDirectory(dir.clone());
    let estate = make_plaintext_estate(&dir, 5);
    let copy = dir.join("already.sqlite");
    export_encrypted_copy(&estate, &copy, &KEY).unwrap();
    let before = std::fs::read(&copy).unwrap();
    let (daemon, log) = recording_daemon(true, true);

    let err = migrate(&copy, &KEY, &daemon, &default_trash()).unwrap_err();

    assert!(matches!(err, MigrationError::SourceNotPlaintext { .. }));
    // The daemon was stopped for the attempt and put back afterwards.
    assert_eq!(*log.lock().unwrap(), ["is_running", "stop", "start"]);
    assert_eq!(std::fs::read(&copy).unwrap(), before);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The copy is absent at stop and ciphertext is in place at restart, so the
/// recorded daemon boundaries bracket the export and swap.
#[test]
fn migrate_stops_the_daemon_before_the_export_and_restarts_it_after_the_swap() {
    let dir = tmp_dir("migrate-daemon-order");
    let _cleanup = TestDirectory(dir.clone());
    let estate = make_plaintext_estate(&dir, 5);
    let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let observations = std::sync::Arc::new(std::sync::Mutex::new((None, None)));
    let (running_log, stop_log, start_log) = (log.clone(), log.clone(), log.clone());
    let (stop_observations, start_observations) = (observations.clone(), observations.clone());
    let (copy, canonical) = (sibling(&estate, ".encrypting"), estate.clone());
    let daemon = DaemonControl::new(
        Box::new(move || {
            running_log.lock().unwrap().push("is_running");
            true
        }),
        Box::new(move || {
            stop_log.lock().unwrap().push("stop");
            stop_observations.lock().unwrap().0 = Some(copy.exists());
            true
        }),
        Box::new(move || {
            start_log.lock().unwrap().push("start");
            start_observations.lock().unwrap().1 =
                Some(detect_estate_file_state(&canonical) == EstateFileState::Ciphertext);
            true
        }),
    );

    let (_, outcome) = migrate(&estate, &KEY, &daemon, &default_trash()).unwrap();

    assert_eq!(*log.lock().unwrap(), ["is_running", "stop", "start"]);
    assert_eq!(*observations.lock().unwrap(), (Some(false), Some(true)));
    assert!(outcome.daemon_was_running && outcome.daemon_restarted);
}

/// A missing table makes verification fail after stop; the daemon restarts,
/// the source bytes survive, and no working copy remains for a retry.
#[test]
fn a_failure_after_the_stop_restarts_the_daemon_over_the_original() {
    let dir = tmp_dir("migrate-stop-count-failure");
    let _cleanup = TestDirectory(dir.clone());
    let estate = make_estate_without_recall_trace(&dir);
    let before = std::fs::read(&estate).unwrap();
    let (daemon, log) = recording_daemon(true, true);

    let err = migrate(&estate, &KEY, &daemon, &default_trash()).unwrap_err();

    assert!(matches!(&err, MigrationError::Sqlite { step, .. } if step == "count recall_trace"), "got {err:?}");
    assert_eq!(*log.lock().unwrap(), ["is_running", "stop", "start"]);
    assert_eq!(std::fs::read(&estate).unwrap(), before);
    assert!(!sibling(&estate, ".encrypting").exists());
}

/// A failed daemon restart is reported without failing migration or undoing
/// the ciphertext swap, so a restart failure does not discard the conversion.
#[test]
fn a_failed_restart_is_reported_and_does_not_fail_the_migration() {
    let dir = tmp_dir("migrate-restart-failure");
    let _cleanup = TestDirectory(dir.clone());
    let estate = make_plaintext_estate(&dir, 5);
    let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let ciphertext_at_start = std::sync::Arc::new(std::sync::Mutex::new(None));
    let (running_log, stop_log, start_log) = (log.clone(), log.clone(), log.clone());
    let (start_observation, canonical) = (ciphertext_at_start.clone(), estate.clone());
    let daemon = DaemonControl::new(
        Box::new(move || {
            running_log.lock().unwrap().push("is_running");
            true
        }),
        Box::new(move || {
            stop_log.lock().unwrap().push("stop");
            true
        }),
        Box::new(move || {
            start_log.lock().unwrap().push("start");
            *start_observation.lock().unwrap() =
                Some(detect_estate_file_state(&canonical) == EstateFileState::Ciphertext);
            false
        }),
    );

    let (_, outcome) = migrate(&estate, &KEY, &daemon, &default_trash()).unwrap();

    // The restart was attempted over the ciphertext, and its failure is what the outcome reports.
    assert_eq!(*log.lock().unwrap(), ["is_running", "stop", "start"]);
    assert_eq!(*ciphertext_at_start.lock().unwrap(), Some(true));
    assert!(outcome.daemon_was_running);
    assert!(!outcome.daemon_restarted);
    assert_eq!(detect_estate_file_state(&estate), EstateFileState::Ciphertext);
}
