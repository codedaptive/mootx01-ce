//! commands/upgrade.rs — §4.8: upgrade to the latest release or a local build.
//!
//!   --from <path>   install a specific binary, no network
//!   --check         print the latest available version, exit
//!   --yes           skip the download confirmation
//!   --no-restart    place the binary but skip restarting services
//!   --db <value>    the estate to upgrade: a registered name, or <dir>/<name>
//!                   for a transient estate (estate migration steps only)
//!
//! The catalog names the estate every migration step opens. Each step
//! quiesces the resident daemon only when the estate's own PID marker names a
//! live resident serving THIS estate (`ResidentFinding::read`).
//!
//! Online path: GitHub latest tag → semver compare → download + SHA-256
//! verify → atomic place. Network failure reports clearly; there is no
//! local-build fallback on the Rust platforms (dev builds use --from).
//! After the placement the install routine (`install_convergence`, the one
//! `mootx01 install` runs) converges the machine in the NEW binary, after the
//! private files (the hashes file, each `db.key`, and the install key backup
//! folder and its records when the backup is a folder, its registry subkey
//! when the backup is the registry and the subkey exists) are restricted to their
//! owner (on Windows only, where nothing changes unless the account running the
//! upgrade owns every one of them and every file's volume keeps access lists,
//! not FAT or exFAT; no other build compiles that step): config defaults, the required model packages, plugin packages, permission tiers,
//! the estate steps as its hook, then the service restart (Linux systemd,
//! Windows Task Scheduler; other platforms print a manual restart note).
//! With --no-restart nothing restarts. On the --from and new-version paths
//! the parent stops the daemon service before placing the binary and
//! restarts it once after the convergence, also after a failed child; the
//! child skips the routine's restart. That hold applies only with Linux
//! per-user systemd or on Windows; where no hold applies, the child's routine
//! restarts the services unless --no-restart. On the already-current path,
//! and on converge-only when the parent holds nothing, the routine restarts
//! the services unless --no-restart.
//!
//! This file holds more than one item because `rust/tests/upgrade/*.rs` read
//! text from this path. It reads the bodies of `run`, `run_convergence`,
//! `run_converging_route`, `run_estate_route`, `run_schema_upgrade` and
//! `run_derivation_quality_rank_backfill`, the two route constants and the
//! retired-model set. `RETIRED_DENSE_FAMILY_MODEL_IDS`, `execute_estate_step`
//! and `run_canonical_payload_convergence` mark where those bodies end.
//! `converge_after_install` holds one of the three `run_convergence` calls
//! the test counts with the definition. Every other item lives in its own file under
//! `upgrade/` (the `#[path]` modules at the end are the exception), and so
//! does each test module declared here without a `#[path]`.

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use genius_locus_kit::{EstateCatalog, EstateManifestEncryption, EstateRecord, EstateRecordKind};
use genius_locus_kit_migrations as manifest_refresh;

use crate::core::release;
use crate::core::resident_finding::ResidentFinding;
use super::agents_held_by_upgrade::{agents_held_by_upgrade, set_agents_held_by_upgrade};
use super::convergence_child_command::convergence_child_command;
use super::under_agents_hold::under_agents_hold;
#[cfg(test)]
use crate::core::clients::join_rel;
use crate::exit;
use crate::commands::read_answer_line::read_answer_line;
use crate::CURRENT_VERSION;

mod owner_cause;
pub(crate) use owner_cause::OwnerCause;
mod step_cause;
pub(crate) use step_cause::StepCause;
mod step_result;
use step_result::StepResult;
mod step_refusal;
pub(crate) use step_refusal::StepRefusal;
mod estate_step;
use estate_step::EstateStep;
mod upgrade_failure;
use upgrade_failure::UpgradeFailure;
mod upgrade_result;
use upgrade_result::UpgradeResult;
mod estate_route;
use estate_route::EstateRoute;
mod installed_binary;
use installed_binary::installed_binary;
mod legacy_install_dir;
use legacy_install_dir::legacy_install_dir;
mod legacy_install_notice;
use legacy_install_notice::legacy_install_notice;
#[cfg_attr(not(windows), allow(dead_code))]
mod converge_legacy_install;
#[cfg(windows)]
use converge_legacy_install::converge_legacy_install;
mod install_options;
pub(crate) use install_options::install_options;
mod runs_install_routine;
pub(crate) use runs_install_routine::runs_install_routine;
mod reexec_outcome;
use reexec_outcome::ReexecOutcome;
mod after_reexec;
use after_reexec::after_reexec;
mod reexec_convergence;
use reexec_convergence::reexec_convergence;
mod report_upgrade_result;
use report_upgrade_result::report_upgrade_result;
mod estate_queue;
mod continue_estate_upgrade;
use continue_estate_upgrade::continue_estate_upgrade;
mod flat_layout_step;
mod run_pre_catalog_estate_steps;
pub(crate) use run_pre_catalog_estate_steps::run_pre_catalog_estate_steps;
mod matrix_records_upgrade_in;
pub(crate) use matrix_records_upgrade_in::matrix_records_upgrade_in;
mod maintenance_registry;
use maintenance_registry::maintenance_registry;
mod grant_reissue_lines;
use grant_reissue_lines::grant_reissue_lines;
mod run_matrix_records_upgrade;
use run_matrix_records_upgrade::run_matrix_records_upgrade;
mod ladder_hop_objects;
use ladder_hop_objects::ladder_hop_objects;
mod repair_audit_chronology_before_schema_open;
pub(crate) use repair_audit_chronology_before_schema_open::repair_audit_chronology_before_schema_open;
mod kg_fact_identity_backfill_line;
use kg_fact_identity_backfill_line::kg_fact_identity_backfill_line;
mod run_search_projection_backfill;
use run_search_projection_backfill::run_search_projection_backfill;
mod run_dense_pooling_convergence;
use run_dense_pooling_convergence::run_dense_pooling_convergence;
mod stale_format_basis_providers;
use stale_format_basis_providers::stale_format_basis_providers;
mod run_span_encode_backfill;
use run_span_encode_backfill::run_span_encode_backfill;
mod run_whole_record_vacuum;
use run_whole_record_vacuum::run_whole_record_vacuum;
mod whole_record_row_counts;
use whole_record_row_counts::whole_record_row_counts;
mod reclaim_vector_rows;
pub(crate) use reclaim_vector_rows::reclaim_vector_rows;
mod run_vector_reclaim;
use run_vector_reclaim::run_vector_reclaim;
mod installed_template_library;
use installed_template_library::installed_template_library;
mod rewind_derivation_acceptance;
use rewind_derivation_acceptance::rewind_derivation_acceptance;
mod open_postgres_estate;
use open_postgres_estate::open_postgres_estate;
mod run_pg_storage_layout;
use run_pg_storage_layout::run_pg_storage_layout;
mod run_preference_table_migration;
use run_preference_table_migration::run_preference_table_migration;
mod run_vault_class_backfill;
use run_vault_class_backfill::run_vault_class_backfill;
mod vault_class_backfill_in;
use vault_class_backfill_in::vault_class_backfill_in;
mod run_fact_source_regrade_repair;
use run_fact_source_regrade_repair::run_fact_source_regrade_repair;
mod access_field_repair_lines;
use access_field_repair_lines::access_field_repair_lines;
mod fingerprint_refresh_line;
use fingerprint_refresh_line::fingerprint_refresh_line;
mod fact_source_regrade_repair_in;
use fact_source_regrade_repair_in::fact_source_regrade_repair_in;
mod manifest_fold_line;
use manifest_fold_line::manifest_fold_line;
mod open_locus_kit_current;
use open_locus_kit_current::open_locus_kit_current;
mod run_preference_table_migration_in;
use run_preference_table_migration_in::run_preference_table_migration_in;
mod preference_storage;
use preference_storage::preference_storage;
mod import_into_other_registered_estates;
use import_into_other_registered_estates::import_into_other_registered_estates;
mod run_recall_time_convergence;
use run_recall_time_convergence::run_recall_time_convergence;
mod run_model_packages_install;
use run_model_packages_install::run_model_packages_install;
mod run_template_fact_reprojection;
use run_template_fact_reprojection::run_template_fact_reprojection;
mod run_ssc_facts_backfill;
use run_ssc_facts_backfill::run_ssc_facts_backfill;
mod run_shared_content_reclaim_if_pending;
use run_shared_content_reclaim_if_pending::run_shared_content_reclaim_if_pending;
mod corpus_counts_migration_core;
pub(crate) use corpus_counts_migration_core::corpus_counts_migration_core;
mod run_corpus_counts_migration;
use run_corpus_counts_migration::run_corpus_counts_migration;
#[cfg(test)] mod remove_redundant_codex_direct_entry_from;
#[cfg(test)] use remove_redundant_codex_direct_entry_from::remove_redundant_codex_direct_entry_from;
mod retire_legacy_encryption_opt_out;
use retire_legacy_encryption_opt_out::retire_legacy_encryption_opt_out;
mod manifest_posture;
use manifest_posture::manifest_posture;
mod kept_declaration;
use kept_declaration::kept_declaration;
mod refresh_manifest;
use refresh_manifest::refresh_manifest;
mod refresh_manifest_with;
use refresh_manifest_with::refresh_manifest_with;
mod posture_refusal_line;
use posture_refusal_line::posture_refusal_line;
mod refuse_posture;
use refuse_posture::refuse_posture;
mod declaration_removed;
use declaration_removed::declaration_removed;
mod encryption_offer_applies;
use encryption_offer_applies::encryption_offer_applies;
mod clear_plaintext_declaration_before_key;
use clear_plaintext_declaration_before_key::clear_plaintext_declaration_before_key;
mod record_encrypted_after_migration;
use record_encrypted_after_migration::record_encrypted_after_migration;
mod write_encrypted_manifest;
use write_encrypted_manifest::write_encrypted_manifest;
mod encrypt_migration_outcome;
use encrypt_migration_outcome::EncryptMigrationOutcome;
mod encrypt_migration_in_order;
use encrypt_migration_in_order::encrypt_migration_in_order;
mod offer_estate_encryption_if_needed;
use offer_estate_encryption_if_needed::offer_estate_encryption_if_needed;
mod still_unencrypted_sibling_lines;
use still_unencrypted_sibling_lines::still_unencrypted_sibling_lines;
use crate::commands::wall_now_millis::wall_now_millis;
mod daemon_control;
pub(crate) use daemon_control::DaemonControl;
mod platform_daemon;
pub(crate) use platform_daemon::PlatformDaemon;
mod no_daemon;
use no_daemon::NoDaemon;
mod with_resident_daemon_quiesced;
pub(crate) use with_resident_daemon_quiesced::with_resident_daemon_quiesced;
mod held_by_enclosing_hold;
use held_by_enclosing_hold::HELD_BY_ENCLOSING_HOLD;
mod hold_resident_daemon_quiesced;
pub(crate) use hold_resident_daemon_quiesced::hold_resident_daemon_quiesced;
mod hold_resident_serving;
pub(crate) use hold_resident_serving::hold_resident_serving;
mod with_resident_serving;
pub(crate) use with_resident_serving::with_resident_serving;
mod is_live_mootx01;
pub(crate) use is_live_mootx01::is_live_mootx01;
mod place_and_report;
use place_and_report::place_and_report;

const ESTATE_ONLY_STEPS: &[EstateStep] = &[
    EstateStep::Schema, EstateStep::MatrixRecords, EstateStep::RetireLegacyEncryptionOptOut,
    EstateStep::RefreshManifest, EstateStep::PgStorageLayout,
    EstateStep::PreferenceTableMigration, EstateStep::VaultClassBackfill,
    EstateStep::FactSourceRegradeRepair, EstateStep::SearchProjectionBackfill, EstateStep::WholeRecordVacuum,
    EstateStep::SharedContentReclaim, EstateStep::RecallTimeConvergence, EstateStep::SscFactsBackfill,
    EstateStep::DensePoolingConvergence, EstateStep::SpanEncodeBackfill, EstateStep::VectorReclaim,
    EstateStep::DerivationQualityRankBackfill, EstateStep::CanonicalPayloadConvergence,
    EstateStep::ModelPackagesInstall, EstateStep::TemplateFactReprojection,
];

const CONVERGENCE_STEPS: &[EstateStep] = &[
    EstateStep::Schema, EstateStep::MatrixRecords, EstateStep::RetireLegacyEncryptionOptOut,
    EstateStep::RefreshManifest, EstateStep::PgStorageLayout,
    EstateStep::PreferenceTableMigration, EstateStep::VaultClassBackfill,
    EstateStep::FactSourceRegradeRepair, EstateStep::SscFactsBackfill, EstateStep::SearchProjectionBackfill,
    EstateStep::WholeRecordVacuum, EstateStep::SharedContentReclaim, EstateStep::RecallTimeConvergence,
    EstateStep::DensePoolingConvergence, EstateStep::SpanEncodeBackfill, EstateStep::VectorReclaim,
    EstateStep::DerivationQualityRankBackfill, EstateStep::CanonicalPayloadConvergence,
    EstateStep::ModelPackagesInstall, EstateStep::TemplateFactReprojection,
];

pub fn run(
    from: Option<String>,
    db: Option<String>,
    check: bool,
    yes: bool,
    no_restart: bool,
    converge_only: bool,
    backfill_only: bool,
) -> ExitCode {
    let now_ms = wall_now_millis();
    let home = crate::core::home_dir::home_dir();

    let catalog_failure = |e: String| {
        println!("mootx01 upgrade: {}", e.strip_prefix("mootx01: ").unwrap_or(&e));
        ExitCode::from(exit::FAILURE)
    };
    if let Err(e) = crate::core::estate_adoption::adopt_before_catalog_open() {
        return catalog_failure(e);
    }
    if let Err(failure) = run_pre_catalog_estate_steps(now_ms) {
        eprintln!("{failure}");
        return ExitCode::from(exit::FAILURE);
    }

    let (record, estate_dirs) = match crate::core::estate_open::catalog(db.as_deref()) {
        Ok(catalog) => (
            catalog.active().clone(),
            catalog.records().iter().map(|r| r.directory.clone()).collect::<Vec<PathBuf>>(),
        ),
        Err(e) => return catalog_failure(e),
    };
    // Pre-encryption orphan guard, before any step runs. An aside beside an absent
    // or zero-length canonical estate is refused here, so no migration, install routine or
    // encryption offer writes into the place where that estate should be. It runs for
    // `--check` too, which would otherwise report a plan for an estate that is absent.
    if let Err(e) = persistence_kit::check_pre_encryption_orphan(&record.database_path()) {
        eprintln!("mootx01 upgrade: {e}");
        return ExitCode::from(exit::FAILURE);
    }
    let estate_only = !runs_install_routine(backfill_only, record.kind == EstateRecordKind::Transient);

    if converge_only && !estate_only {
        let payload = std::env::var_os(super::required_models::PAYLOAD_DIR_ENV)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from);
        let payload_dirs = payload.as_deref().map(super::required_models::payload_dirs_of).unwrap_or_default();
        let binary = installed_binary(&home);
        set_agents_held_by_upgrade(super::upgrade_agents_held::agents_held_by_parent(
            std::env::var(super::upgrade_agents_held::CHILD_ENV_KEY).ok().as_deref()));
        return ExitCode::from(if report_upgrade_result(run_convergence(&record, &estate_dirs, &home, &binary, payload.as_deref(), payload_dirs, no_restart, now_ms)) { exit::OK } else { exit::FAILURE });
    }

    if estate_only {
        if record.kind == EstateRecordKind::Transient && !backfill_only {
            println!(
                "Transient estate '{}' at {}: running the estate migration steps only.",
                record.name,
                record.directory.display()
            );
        }
        // One quiesce around the whole sequence (one Keychain read).
        let settled = run_estate_route(EstateRoute::EstateOnly,
            |work| hold_resident_daemon_quiesced(&record.pid_path(), &PlatformDaemon, work),
            &mut |step| execute_estate_step(&record, step, now_ms));
        return ExitCode::from(if report_upgrade_result(settled) { exit::OK } else { exit::FAILURE });
    }

    // Local-build path: --from skips the online check entirely.
    if let Some(path) = from {
        let src = PathBuf::from(&path);
        if !src.exists() {
            eprintln!("mootx01 upgrade: no binary at {path}");
            return ExitCode::from(exit::FAILURE);
        }
        // The --from build's directory is the release payload: its share
        // tree, when present and verified, supplies the required models.
        let payload = src.parent().map(std::path::Path::to_path_buf).unwrap_or_default();
        let code = under_agents_hold(super::upgrade_agents_hold_platform::platform_agents_hold(no_restart), |held| {
            let code = place_and_report(&src, &home);
            if code != ExitCode::from(exit::OK) { return code; }
            if report_upgrade_result(converge_after_install(&record, &estate_dirs, db.as_deref(), &home, no_restart, held, &payload, now_ms)) { code } else { ExitCode::from(exit::FAILURE) }
        });
        // The offer runs after the hold, as on the new-version path below.
        if code == ExitCode::from(exit::OK) { offer_estate_encryption_if_needed(&record, now_ms); }
        return code;
    }

    // Online: resolve the latest version.
    let latest = match release::latest_version() {
        Ok(v) => v,
        Err(e) => {
            eprintln!(
                "mootx01 upgrade: cannot reach the release feed ({e}). \
                 For a local build use `mootx01 upgrade --from <path>`."
            );
            return ExitCode::from(exit::FAILURE);
        }
    };

    if check {
        println!("Latest available: v{latest} (installed: v{CURRENT_VERSION})");
        return ExitCode::from(exit::OK);
    }

    match release::is_newer(&latest, CURRENT_VERSION) {
        Some(true) => {}
        Some(false) => {
            println!("Already up to date (v{CURRENT_VERSION}).");
            let payload_dirs = std::env::current_exe().map(|exe| super::payload_dirs_beside::payload_dirs_beside(&exe)).unwrap_or_default();
            if !report_upgrade_result(run_convergence(&record, &estate_dirs, &home, &installed_binary(&home), None, payload_dirs, no_restart, now_ms)) {
                return ExitCode::from(exit::FAILURE);
            }
            offer_estate_encryption_if_needed(&record, now_ms);
            return ExitCode::from(exit::OK);
        }
        None => {
            eprintln!(
                "mootx01 upgrade: cannot compare versions ('{latest}' vs '{CURRENT_VERSION}')."
            );
            return ExitCode::from(exit::FAILURE);
        }
    }

    println!("New version available: v{CURRENT_VERSION} → v{latest}");
    if !yes {
        print!("Download and install v{latest}? Type 'yes' to confirm: ");
        let _ = io::stdout().flush();
        let line = read_answer_line(&mut io::stdin().lock());
        if line.trim() != "yes" {
            println!("Aborted.");
            return ExitCode::from(exit::FAILURE);
        }
    }

    let (binary, tmp) = match release::download_and_verify(&latest) {
        Ok(pair) => pair,
        Err(e) => {
            eprintln!("mootx01 upgrade: {e}");
            return ExitCode::from(exit::FAILURE);
        }
    };
    // The extracted archive is the release payload the re-executed binary
    // copies the required models from, so it is removed only after the
    // convergence. The encryption offer runs after the hold has restarted the
    // daemon (or, with no hold, after the convergence's own restart unless
    // `--no-restart`), so a decline leaves a fully converged install and an
    // accept owns its own stop/start sequence; the backfill runs first
    // (unattended correctness migration before the TTY-gated opt-in offer).
    let code = under_agents_hold(super::upgrade_agents_hold_platform::platform_agents_hold(no_restart), |held| {
        let code = place_and_report(&binary, &home);
        if code != ExitCode::from(exit::OK) { return code; }
        println!("Upgraded to v{latest}. Run `mootx01 status` to confirm.");
        if report_upgrade_result(converge_after_install(&record, &estate_dirs, db.as_deref(), &home, no_restart, held, &tmp, now_ms)) { code } else { ExitCode::from(exit::FAILURE) }
    });
    let _ = std::fs::remove_dir_all(&tmp);
    if code == ExitCode::from(exit::OK) { offer_estate_encryption_if_needed(&record, now_ms); }
    code
}

/// The post-install convergence steps, run in the binary that was JUST
/// INSTALLED rather than in this image.
///
/// Without the re-execution every step here would run the version being
/// replaced, so a fix to any of them could never apply on the run that
/// installed it.
///
/// Falls back to converging in THIS image only when the installed binary cannot
/// be launched, using this command's `now_ms`; a re-executed child reads its own
/// instant. A launched child failure is returned without retrying older code.
/// `payload` is the directory the new binary came from
/// (the extracted archive, or the --from build's directory); both routes copy
/// the required models from its share tree when that copy verifies. The
/// fallback passes `estate_dirs`, the catalog's estate directories, to the
/// convergence sequence's owner-only pass; the child resolves its own.
/// `agents_held`: the caller's hold has the daemon stopped and restarts it
/// itself, so neither the child nor the fallback restarts the services, and
/// their resident checks say the upgrade holds the daemon.
///
/// NOTE ON REACH: this only helps when the ALREADY-INSTALLED binary carries it.
/// Upgrading FROM a version without this logic still converges with that old
/// version's code — the installer cannot be fixed from the release it installs.
fn converge_after_install(record: &EstateRecord, estate_dirs: &[PathBuf], db: Option<&str>, home: &std::path::Path,
                          no_restart: bool, agents_held: bool, payload: &std::path::Path, now_ms: i64) -> UpgradeResult {
    let installed = installed_binary(home);
    after_reexec(reexec_convergence(&installed, db, no_restart, agents_held, payload), || {
        set_agents_held_by_upgrade(agents_held);
        let converged = run_convergence(record, estate_dirs, home, &installed, Some(payload).filter(|p| !p.as_os_str().is_empty()),
            super::required_models::payload_dirs_of(payload), no_restart || agents_held, now_ms);
        set_agents_held_by_upgrade(false);
        converged
    })
}

/// The convergence sequence. It first restricts the private files (the
/// sensitivity hashes file in the configuration directory, the install key of
/// each of `estate_dirs`, and the install key backup folder with its record
/// files when the backup is a folder, or the backup's registry subkey when the
/// backup is the registry and the subkey exists) to their owner on Windows. It
/// opens each file once and restricts it through that one handle, and first
/// checks that the account running the upgrade owns every target, restricting
/// none unless it does: a target another account owns is refused, naming the
/// target. A file on a volume that keeps no access lists (FAT, exFAT) is
/// refused, naming the file, with nothing changed. A file reached through a
/// link, a junction, a placeholder, a subst or mapped drive or an 8.3 short
/// name, or with more than one hard link, is refused, naming the file, with
/// nothing changed; a missing file is skipped. Any of these refusals, a
/// failure there, or a backup location that cannot be resolved fails the
/// upgrade as the `owner-only-private-files` step on Windows, before anything
/// else runs; elsewhere the step is not compiled and
/// `estate_dirs` is unused. Then the install routine for the binary at `binary`
/// (`install_convergence::run`, the one `mootx01 install` runs) with the
/// estate migration steps as its hook. The required models are placed before
/// the hook (the span encode backfill needs the encoder); the migration steps
/// and the reclaim both need a quiesced estate and run before the routine's
/// restart, so the restarted daemon serves the migrated rows. The estate
/// hooks receive this executing command's signed epoch-millisecond `now_ms`.
fn run_convergence(record: &EstateRecord,
                   #[cfg_attr(not(windows), allow(unused_variables))] estate_dirs: &[PathBuf],
                   home: &std::path::Path, binary: &std::path::Path, archive_root: Option<&std::path::Path>,
                   payload_dirs: Vec<PathBuf>, no_restart: bool, now_ms: i64) -> UpgradeResult {
    #[cfg(windows)]
    {
        super::upgrade_owner_only_private_files::restrict_private_files_on_this_platform(
            &EstateCatalog::configuration_directory(), estate_dirs,
        ).map_err(|cause| UpgradeFailure::EstateStep { step: EstateStep::OwnerOnlyPrivateFiles, cause })?;
    }
    let install = moot_product_identity::installed_share::install_dir(binary);
    let share_root = install.parent().unwrap_or(&install);
    #[cfg(windows)]
    converge_legacy_install(home, binary, &EstateCatalog::configuration_directory());
    match super::ort_library::converge_ort_library(archive_root, share_root, &EstateCatalog::configuration_directory()) {
        Ok(Some(outcome)) => println!("{}", outcome.line(&share_root.join("lib").join(super::ort_library::LIBRARY_FILE_NAME))),
        Ok(None) => {}
        Err(error) => eprintln!("mootx01 upgrade: warning: ONNX Runtime library: {error}"),
    }
    let steps = super::install_convergence::ProductionSteps {
        home: home.to_path_buf(), binary: binary.to_path_buf(), payload_dirs,
    };
    run_converging_route(&install_options(no_restart), &steps,
        |work| hold_resident_daemon_quiesced(&record.pid_path(), &PlatformDaemon, work),
        &mut |step| execute_estate_step(record, step, now_ms))
}

/// The same route boundary production and injected tests use. The install
/// routine keeps its Bool hook; the enclosing CLI retains the typed failure.
fn run_converging_route(
    options: &super::install_convergence::Options,
    steps: &dyn super::install_convergence::Steps,
    hold: impl FnOnce(&mut dyn FnMut() -> UpgradeResult) -> Option<UpgradeResult>,
    execute: &mut dyn FnMut(EstateStep) -> StepResult,
) -> UpgradeResult {
    let mut result = Ok(());
    super::install_convergence::run(options, steps, || {
        result = run_estate_route(EstateRoute::Convergence, hold, execute);
        result.is_ok()
    });
    result
}

/// Fail at the first failed estate step, before a later writer or routine
/// restart can run. A missing hold result is refusal, never successful no-work.
fn run_estate_route(
    route: EstateRoute,
    hold: impl FnOnce(&mut dyn FnMut() -> UpgradeResult) -> Option<UpgradeResult>,
    execute: &mut dyn FnMut(EstateStep) -> StepResult,
) -> UpgradeResult {
    let ordered = match route {
        EstateRoute::EstateOnly => ESTATE_ONLY_STEPS,
        EstateRoute::Convergence => CONVERGENCE_STEPS,
    };
    {
        let mut work = || {
            for &step in ordered {
                let result = execute(step);
                // Model-package policy is distinct from estate conversion:
                // estate-only gates it, converging routes report and continue.
                if route == EstateRoute::Convergence && step == EstateStep::ModelPackagesInstall { continue; }
                result.map_err(|cause| UpgradeFailure::EstateStep { step, cause })?;
            }
            Ok(())
        };
        hold(&mut work).ok_or(UpgradeFailure::EstateStep {
            step: EstateStep::EstateQuiesce, cause: StepCause::Refused(StepRefusal::Quiesce),
        })??;
    }
    // Keep this Rust-only step after the hold, with its shipped membership.
    if route == EstateRoute::Convergence {
        execute(EstateStep::CorpusCountsMigration).map_err(|cause| UpgradeFailure::EstateStep {
            step: EstateStep::CorpusCountsMigration, cause,
        })?;
    }
    Ok(())
}

fn execute_estate_step(record: &EstateRecord, step: EstateStep, now_ms: i64) -> StepResult {
    let admission = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
    match step {
        EstateStep::Schema => run_schema_upgrade(record, &admission, now_ms),
        EstateStep::MatrixRecords => run_matrix_records_upgrade(record, &admission, now_ms),
        EstateStep::RetireLegacyEncryptionOptOut => retire_legacy_encryption_opt_out(record, &admission, now_ms),
        EstateStep::RefreshManifest => refresh_manifest(record, &admission, now_ms),
        EstateStep::PgStorageLayout => run_pg_storage_layout(record, &admission),
        EstateStep::PreferenceTableMigration => run_preference_table_migration(record, &admission, now_ms),
        EstateStep::VaultClassBackfill => run_vault_class_backfill(record),
        EstateStep::FactSourceRegradeRepair => run_fact_source_regrade_repair(record, &admission, now_ms),
        EstateStep::SscFactsBackfill => run_ssc_facts_backfill(record, now_ms),
        EstateStep::SearchProjectionBackfill => run_search_projection_backfill(record),
        EstateStep::WholeRecordVacuum => run_whole_record_vacuum(record, now_ms),
        EstateStep::SharedContentReclaim => run_shared_content_reclaim_if_pending(record, &admission, now_ms),
        EstateStep::RecallTimeConvergence => run_recall_time_convergence(record, &admission, now_ms),
        EstateStep::DensePoolingConvergence => run_dense_pooling_convergence(record, now_ms),
        EstateStep::SpanEncodeBackfill => run_span_encode_backfill(record, now_ms),
        EstateStep::VectorReclaim => run_vector_reclaim(record, now_ms),
        EstateStep::DerivationQualityRankBackfill => run_derivation_quality_rank_backfill(record, &admission, now_ms),
        EstateStep::CanonicalPayloadConvergence => run_canonical_payload_convergence(record, &admission, now_ms),
        EstateStep::ModelPackagesInstall => run_model_packages_install(record),
        EstateStep::TemplateFactReprojection => run_template_fact_reprojection(record, &admission, now_ms),
        EstateStep::CorpusCountsMigration => run_corpus_counts_migration(record, &admission, now_ms),
        EstateStep::EstateQuiesce | EstateStep::ChildConvergence | EstateStep::OwnerOnlyPrivateFiles
        | EstateStep::FlatLayoutAdoption =>
            Err(StepCause::refused("route boundary is not an estate conversion callback")),
    }
}

fn run_schema_upgrade(record: &EstateRecord, admission: &persistence_kit_schema_migrations::SchemaUpgradeAdmission, now_ms: i64) -> StepResult {
    use std::sync::Arc;
    use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
    use locus_kit::schema;
    use locus_kit_schema_migrations::{upgrade_path, SchemaUpgradePath};
    use persistence_kit::sqlite::SqliteStorage;
    use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
    use schema_step_recorder::SchemaStepOperation;
    use uuid::Uuid;

    let estate = record.database_path();
    // Absent estate means first run — serve creates new estates at the current version.
    if !estate.exists() {
        return Ok(());
    }
    let Some(ok) = with_resident_daemon_quiesced(
        &record.pid_path(),
        "schema upgrade",
        &PlatformDaemon,
        || {
            let result = (|| -> Result<String, StepCause> {
                if genius_locus_kit::estate_database_classifier::sqlite_file(&estate)
                    .map_err(|e| StepCause::owner_debug(e).context("estate database classification"))?
                    .is_some()
                {
                    return Ok(format!(
                        "no LocusKit ledger row; schema {} is created on the first open",
                        schema::SCHEMA_VERSION
                    ));
                }
                let config = EstateConfiguration::new(
                    Uuid::new_v4(),
                    BackendConfiguration::Sqlite {
                        path: estate.display().to_string(),
                        busy_timeout_secs: 5.0,
                    },
                );
                let sqlite = Arc::new(SqliteStorage::new(config).map_err(StepCause::owner_display)?);
                let storage: Arc<dyn Storage> = sqlite.clone();
                let stored = storage
                    .current_schema_version_for(schema::KIT_ID)
                    .map_err(StepCause::owner_display)?;
                let upgrade_path = upgrade_path(stored);
                if let SchemaUpgradePath::Unsupported { found } = upgrade_path {
                    return Err(StepCause::Refused(StepRefusal::UnsupportedSchema { found }));
                }
                let is_sqlite = record.backend == genius_locus_kit::EstateBackend::Sqlite;
                let mut audit_repaired = false;
                if is_sqlite {
                    if let Some(report) = repair_audit_chronology_before_schema_open(&sqlite, admission, now_ms)
                        .map_err(|e| StepCause::owner_display(e).context("audit chronology repair refused"))? {
                        schema_step_recorder::record(SchemaStepOperation::AuditRepair);
                        audit_repaired = true;
                        if report.rows_repaired > 0 || !report.rebuilt_indexes.is_empty() {
                            println!("  ✓ schema: audit chronology repaired: {} row(s) restored, {} index(es) rebuilt",
                                report.rows_repaired, report.rebuilt_indexes.len());
                        }
                    }
                }
                let not_an_estate = is_sqlite && !audit_repaired && upgrade_path == SchemaUpgradePath::Fresh;
                if !not_an_estate {
                    schema_step_recorder::record(SchemaStepOperation::StorageLayoutUpgrade);
                    persistence_kit_schema_migrations::upgrade_storage_layout(storage.as_ref(), Some(admission))
                        .map_err(|e| StepCause::owner_display(e).context("storage layout upgrade"))?;
                }
                let mut stamped_format = false;
                let outcome = match upgrade_path {
                    SchemaUpgradePath::Unsupported { found } => Err(StepCause::Refused(StepRefusal::UnsupportedSchema { found })),
                    SchemaUpgradePath::Current => {
                        schema_step_recorder::record(SchemaStepOperation::SchemaOpen);
                        open_locus_kit_current(storage.as_ref(), false)?;
                        let format_store = EstateFormatStore::new(Arc::clone(&storage));
                        if format_store.read_if_present().map_err(|e| StepCause::owner_debug(e).context("estate-format read"))?.is_none() {
                            schema_step_recorder::record(SchemaStepOperation::FormatStamp);
                            format_store.stamp(EstateFormatVersion::V1_0, now_ms).map_err(|e| StepCause::owner_debug(e).context("estate-format stamp"))?;
                            stamped_format = true;
                        }
                        Ok(format!(
                            "already at LocusKit schema {}{}",
                            schema::SCHEMA_VERSION,
                            if stamped_format { "; estate format stamped 1.0 for the migration chain" } else { "" }
                        ))
                    }
                    // A non-empty SQLite file with no tables skipped the repair:
                    // it is neither new (only a zero-length file is) nor an
                    // estate, so it is refused before any stamp or schema write (S-513).
                    SchemaUpgradePath::Fresh if not_an_estate =>
                        Err(StepCause::Refused(StepRefusal::NotAnEstate)),
                    SchemaUpgradePath::Fresh => {
                        let format_store = EstateFormatStore::new(Arc::clone(&storage));
                        if audit_repaired && format_store.read_if_present().map_err(|e| StepCause::owner_debug(e).context("estate-format read"))?.is_none() {
                            schema_step_recorder::record(SchemaStepOperation::FormatStamp);
                            format_store.stamp(EstateFormatVersion::V1_0, now_ms).map_err(|e| StepCause::owner_debug(e).context("estate-format stamp"))?;
                            stamped_format = true;
                        }
                        Ok(format!("no LocusKit ledger row{}",
                            if stamped_format { "; estate format stamped 1.0 for the migration chain" } else { "" }))
                    }
                    SchemaUpgradePath::Upgrade { from } => {
                        let undated = storage
                            .row_store()
                            .count(
                                "drawers",
                                Some(&persistence_kit::predicate::StoragePredicate::IsNull(
                                    persistence_kit::types::Column::new("drawers", "eventTime"),
                                )),
                            )
                            .map_err(StepCause::owner_display)?;
                        schema_step_recorder::record(SchemaStepOperation::LocusKitUpgrade);
                        let upgraded = locus_kit_schema_migrations::upgrade_locus_kit_schema(
                            storage.as_ref(),
                            Some(admission),
                            &|key: &str| vault_kit::drawer_mapping::DrawerMapping::lineage_id(key),
                            schema::SCHEMA_VERSION,
                        )
                        .map_err(|e| StepCause::owner_display(e).context("LocusKit schema upgrade"))?;
                        if let Some(backfill) = &upgraded.identity_backfill {
                            println!("{}", kg_fact_identity_backfill_line(backfill));
                        }
                        schema_step_recorder::record(SchemaStepOperation::SchemaOpen);
                        open_locus_kit_current(storage.as_ref(), false)?;
                        let after = storage
                            .current_schema_version_for(schema::KIT_ID)
                            .map_err(StepCause::owner_display)?;
                        if after != schema::SCHEMA_VERSION {
                            Err(StepCause::Refused(StepRefusal::SchemaVersionMismatch {
                                expected: schema::SCHEMA_VERSION, found: after,
                            }))
                        } else {
                            let format_store = EstateFormatStore::new(Arc::clone(&storage));
                            if format_store.read_if_present().map_err(|e| StepCause::owner_debug(e).context("estate-format read"))?.is_none() {
                                schema_step_recorder::record(SchemaStepOperation::FormatStamp);
                                format_store.stamp(EstateFormatVersion::V1_0, now_ms).map_err(|e| StepCause::owner_debug(e).context("estate-format stamp"))?;
                                stamped_format = true;
                            }
                            let hop_objects = ladder_hop_objects(from);
                            let repaired = if undated > 0 {
                                format!(
                                    "; {undated} memor{} with no event time took {} creation time",
                                    if undated == 1 { "y" } else { "ies" },
                                    if undated == 1 { "its" } else { "their" }
                                )
                            } else {
                                String::new()
                            };
                            Ok(format!("LocusKit {from} → {after} ({hop_objects}){repaired}{}",
                                if stamped_format { "; estate format stamped 1.0 for the migration chain" } else { "" }))
                        }
                    }
                };
                let closed = storage.close().map_err(StepCause::owner_display);
                outcome.and_then(|report| closed.map(|()| report))
            })();
            match result {
                Ok(msg) => {
                    println!("  ✓ schema: {msg}");
                    Ok(())
                }
                Err(e) => {
                    let advice = match &e {
                        StepCause::Refused(StepRefusal::SchemaVersionMismatch { .. }) =>
                            ". Run `mootx01 upgrade` to retry.",
                        _ => "",
                    };
                    println!("  ✗ schema upgrade {e}{advice}");
                    Err(e)
                }
            }
        },
    ) else {
        return Err(StepCause::Refused(StepRefusal::Quiesce));
    };
    ok
}

/// Models whose vector rows `mootx01 upgrade` reclaims: the three retired
/// audition families (NMF, PPMI, FDC). Their rows serve nothing at 19 or 20.
///
/// `lsa-v1` is NOT in this set: LSA is the second signal of the default
/// ensemble (`corpus_kit_providers::default_ensemble`), so every estate
/// carries live `lsa-v1` rows and the reclaim must leave them in place.
const RETIRED_DENSE_FAMILY_MODEL_IDS: [&str; 3] = ["nmf-v1", "ppmi-v1", "fdc-v1"];

fn run_derivation_quality_rank_backfill(record: &EstateRecord, admission: &persistence_kit_schema_migrations::SchemaUpgradeAdmission, now_ms: i64) -> StepResult {
    use genius_locus_kit::EstateCoordinator;
    use locus_kit::drawer_store::DrawerStore;
    use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
    use locus_kit::estate_types::OwnerCredentials;

    let estate = record.database_path();
    if !estate.exists() {
        return Ok(());
    }
    let Some(ok) = with_resident_daemon_quiesced(
        &record.pid_path(),
        "derivation quality rank backfill",
        &PlatformDaemon,
        || {
            let result = (|| -> Result<(genius_locus_kit_migrations::DerivationQualityRankBackfillReport,
                genius_locus_kit_migrations::DerivationOutcomeSpellingReport,
                genius_locus_kit_migrations::TypedFactRederiveReport, bool), StepCause> {
                // Maintenance open: runs the migration chain (the 1.15 → 1.16
                // capsule adds the column) without seeding content.
                let reg = maintenance_registry(&estate.display().to_string(), now_ms)?;
                drop(reg);
                let store: std::sync::Arc<dyn DrawerStore> = std::sync::Arc::new(
                    SqliteDrawerStore::from_path(&estate.display().to_string(), now_ms, None, 5.0)
                        .map_err(StepCause::owner_display)?);
                let storage = store.storage().ok_or_else(|| StepCause::refused("drawer store exposes no storage"))?;
                let ranks = genius_locus_kit_migrations::backfill_derivation_quality_ranks(storage.clone(), Some(admission))
                    .map_err(StepCause::owner_debug)?;
                let spellings = genius_locus_kit_migrations::normalize_derivation_outcome_spellings(storage.clone(), Some(admission))
                    .map_err(StepCause::owner_debug)?;
                let typed = genius_locus_kit_migrations::rederive_retired_typed_fact_results(storage, Some(admission))
                    .map_err(StepCause::owner_debug)?;
                // The acceptance cursor lives in the estate's queue sibling,
                // which the coordinator opens. The upgrade tool is not the
                // estate's owner; the substrate checks only that the owner id
                // is non-empty.
                let mut coordinator = EstateCoordinator::new();
                let handle = coordinator.open(store, OwnerCredentials::new("mootx01-upgrade"), 0, 100)
                    .map_err(StepCause::owner_debug)?;
                let rewound = rewind_derivation_acceptance(&coordinator, &handle)?;
                Ok((ranks, spellings, typed, rewound))
            })();
            match result {
                Ok((report, spellings, typed, rewound)) => {
                    println!("  ✓ derivation quality ranks: {} backfilled, {} already current, {} without a result (of {})",
                        report.backfilled, report.current, report.missing, report.examined);
                    println!("  ✓ derivation outcome spellings: {} results and {} acceptances rewritten",
                        spellings.results, spellings.acceptances);
                    println!("  ✓ typed fact identity: {} sources re-derive under the shared revision, {} already owed, \
                              {} already current, {} superseded (of {} accepted results)",
                        typed.marked, typed.already_owed, typed.current, typed.superseded, typed.examined);
                    println!("  ✓ derivation acceptance: {}",
                        if rewound { "cursor rewound; the next receiver pass checks every received result again" }
                        else { "no cursor to rewind" });
                    Ok(())
                }
                Err(e) => {
                    println!("  ✗ derivation quality rank backfill failed: {e}\n    Ranks already written stay. Run `mootx01 upgrade` to retry.");
                    Err(e)
                }
            }
        },
    ) else {
        return Err(StepCause::Refused(StepRefusal::Quiesce));
    };
    ok
}

fn run_canonical_payload_convergence(record: &EstateRecord, admission: &persistence_kit_schema_migrations::SchemaUpgradeAdmission, now_ms: i64) -> StepResult {
    use locus_kit::drawer_store::DrawerStore;
    use locus_kit::drawer_store_sqlite::SqliteDrawerStore;

    let estate = record.database_path();
    if !estate.exists() {
        return Ok(());
    }
    let Some(ok) = with_resident_daemon_quiesced(
        &record.pid_path(),
        "canonical payload convergence",
        &PlatformDaemon,
        || {
            let result = (|| -> Result<genius_locus_kit_migrations::CanonicalPayloadConvergenceReport, StepCause> {
                // Maintenance open: runs the migration chain without seeding
                // content (upgrade never creates content).
                let reg = maintenance_registry(&estate.display().to_string(), now_ms)?;
                drop(reg);
                let store = SqliteDrawerStore::from_path(&estate.display().to_string(), now_ms, None, 5.0)
                    .map_err(StepCause::owner_display)?;
                let storage = store.storage().ok_or_else(|| StepCause::refused("drawer store exposes no storage"))?;
                genius_locus_kit_migrations::converge_canonical_payloads(storage, Some(admission)).map_err(StepCause::owner_debug)
            })();
            match result {
                Ok(report) => {
                    println!("  ✓ canonical payloads: {} rewritten to the shared format, {} already current, {} unreadable (of {})",
                        report.rewritten, report.current, report.unreadable, report.examined);
                    Ok(())
                }
                Err(e) => {
                    println!("  ✗ canonical payload convergence failed: {e}\n    Rows already rewritten keep the shared format. Run `mootx01 upgrade` to retry.");
                    Err(e)
                }
            }
        },
    ) else {
        return Err(StepCause::Refused(StepRefusal::Quiesce));
    };
    ok
}

/// The recording daemon control shared by every command test that pins the
/// resident-quiesce rule (`upgrade` steps).
#[cfg(test)]
pub(crate) mod daemon_test_support;

#[cfg(test)] mod manifest_posture_tests;
#[cfg(test)] mod tests;
#[cfg(test)] mod open_locus_kit_current_tests;
#[cfg(test)] mod preference_table_step_tests;
#[cfg(test)] mod vault_class_step_tests;
#[cfg(test)] mod fact_source_regrade_repair_step_tests;
#[cfg(test)] mod access_field_repair_step_tests;
#[cfg(test)] mod shared_store_tests;
#[cfg(test)] mod estate_step_result_tests;
#[cfg(test)] mod owner_text_boundary_tests;

#[path = "upgrade_schema_step_recorder.rs"] mod schema_step_recorder;
#[cfg(any(test, feature = "test-support"))] #[path = "upgrade_schema_step_operations.rs"] mod schema_step_operations;
#[cfg(any(test, feature = "test-support"))] #[path = "upgrade_schema_step_outcome.rs"] mod schema_step_outcome;
#[cfg(any(test, feature = "test-support"))]
pub use schema_step_operations::schema_step_operations;
#[cfg(any(test, feature = "test-support"))]
mod upgrade_chain_step_operations;
#[cfg(any(test, feature = "test-support"))]
pub use upgrade_chain_step_operations::upgrade_chain_step_operations;
#[cfg(any(test, feature = "test-support"))]
mod flat_layout_step_outcome;
#[cfg(any(test, feature = "test-support"))]
pub use flat_layout_step_outcome::FlatLayoutStepOutcome;
#[cfg(any(test, feature = "test-support"))]
mod flat_layout_step_report;
#[cfg(any(test, feature = "test-support"))]
pub use flat_layout_step_report::flat_layout_step_report;
#[cfg(any(test, feature = "test-support"))]
mod without_resident_daemon;
#[cfg(any(test, feature = "test-support"))]
pub use without_resident_daemon::without_resident_daemon;
#[cfg(any(test, feature = "test-support"))]
mod pre_catalog_estate_steps_report;
#[cfg(any(test, feature = "test-support"))]
pub use pre_catalog_estate_steps_report::pre_catalog_estate_steps_report;
#[cfg(any(test, feature = "test-support"))]
pub use schema_step_outcome::SchemaStepOutcome;
#[cfg(any(test, feature = "test-support"))]
pub use schema_step_recorder::SchemaStepOperation;
#[cfg(test)] #[path = "upgrade_audit_chronology_tests.rs"] mod audit_chronology_tests;
#[cfg(test)] #[path = "upgrade_grant_wire_form_tests.rs"] mod grant_wire_form_tests;
#[cfg(test)] #[path = "upgrade_still_unencrypted_tests.rs"] mod still_unencrypted_tests;
#[cfg(test)] #[path = "upgrade_postgres_tests.rs"] mod upgrade_postgres_tests;
#[cfg(test)] #[path = "upgrade_owner_only_refusal_text_tests.rs"] mod owner_only_refusal_text_tests;
#[cfg(test)] #[path = "../../tests/support/unopenable_estate.rs"] mod unopenable_estate;
