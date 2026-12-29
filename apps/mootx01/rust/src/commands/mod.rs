//! commands/mod.rs — subcommand dispatch.
//! The commands index: its `mod` lines and re-exports, plus `dispatch`, which stays here because
//! rust/tests/onnx_runtime_load_dispatch/dispatch_order.rs reads this file's text for it.

use std::process::ExitCode;

use crate::cli::Command;

/// The line `drain` prints after the basis retrain: complete, degraded or not run.
mod basis_retrain_outcome;
/// The line `drain` prints for the basis retrain once its enqueue has answered.
mod basis_retrain_pay_line;
/// The line `drain` prints when the basis retrain's owed check fails.
mod basis_retrain_owed_error_line;
/// The line a command prints when a GLK step finds its estate closed.
mod closed_estate_line;
/// The step `drain` runs to queue the drawers no encode job covers, and its lines.
mod drain_owed_sweep;
/// The line `drain` prints for one fact-extraction settle call, and whether the estate closed.
mod drain_fact_settle_line;
/// The line `drain` prints when no mootai sits beside the current executable.
mod drain_mootai_absent_line;
pub mod db;
pub mod codex_memory;
pub mod drain;
pub mod dream;
mod dream_error_line;
mod dream_exit_code;
mod run_dreaming_cycle;
/// `enable`/`disable` feature toggles and `hook-capture` entry point.
pub mod enable;
pub mod facts;
/// `models install`: the fact-extraction model packages a models manifest names.
pub mod models;
pub mod ort_library;
/// Harness Memory Mode — routes Claude Code project-memory writes into the
/// MOOTx01 estate via a PreToolUse hook and settings.json merge.
pub mod harness_memory;
/// Install's `reuse` answer: converts the existing estate, resets moot-mgr history, activates it.
pub mod adopt_reused_estate;
pub mod install;
/// The install routine `install` and `upgrade` both run (config defaults,
/// required models, plugin packages, permission tiers, restart).
pub mod install_convergence;
/// `manager-lane setup`: opens a manager lane setup window; the code goes to the controlling terminal only.
pub mod manager_lane_setup;
/// The required model packages (the span encoder) in the share slot.
pub mod required_models;
/// The models directories a release payload beside the binary may hold.
pub mod payload_dirs_beside;
/// The model licence notices file the required-model step places.
pub mod model_notices;
pub mod payload_file_outcome;
pub mod place_payload_file;
pub mod shipped_models_manifest;
pub mod botlink;
/// `preference` — the user-owned estate switches, read and written as rows of the estate preferences table.
pub mod preference;
/// `recall-effort` / `candidate-pick` — the server's two recall settings, rows of the estate's preferences table.
pub mod recall_settings;
/// `jev-judge` — the optional cloud fact judge's switch and key, rows of the estate's preferences table.
pub mod jev_judge;
pub mod proxy;
pub mod query;
pub mod reindex;
pub mod serve;
/// The resident serve's gate liveness exit: its host name and the markers it removes.
mod serve_gate_liveness_exit;
/// What `serve` does with a mount the runtime skips: keeps its report, then logs its redacted line.
mod report_runtime_skipped_mount_with;
/// Whether a serve's `--db` selected the install catalog's active estate record.
pub mod serves_active_estate;
#[cfg(feature = "amk-community-hook")]
pub(crate) mod served_community_handler_for;
#[cfg(feature = "amk-community-hook")]
mod start_served_manager_lane;
pub mod status;
pub mod uninstall;
pub mod upgrade;
/// The `upgrade` pass that restricts the private files (sensitivity hashes, install keys) to their owner on Windows.
pub(crate) mod upgrade_owner_only_private_files;
/// The owner-only pass's two-phase restriction: every target is opened and checked before any target is restricted.
pub(crate) mod restrict_private_files;
/// Why the owner-only pass could not open or restrict one target file.
pub(crate) mod target_refusal;
/// Why the owner-only pass stopped: a target it could not handle, one another account owns, a redirected file, or a file on a volume that keeps no access lists.
pub(crate) mod owner_only_pass_error;
/// Maps why the owner-only pass stopped to the upgrade step's cause.
pub(crate) mod owner_only_pass_step_cause;
/// The registry key the owner-only pass checks and restricts after the files.
pub(crate) mod key_target;
/// The install key backup folder's paths the owner-only pass restricts.
pub(crate) mod backup_paths;
/// What an upgrade convergence step still owes, by step name.
pub mod converge_debt_recording;
/// The durable convergence debt record, `upgrade-owed.json` in the estate directory.
pub mod converge_debt_ledger;
/// The OS's text for an I/O error, as C's strerror gives it.
pub(crate) mod os_error_text;
pub(crate) mod prompt_select;
pub(crate) mod read_answer_line;
pub(crate) mod replaceable_estate_files;
/// The payments the `ssc-facts-backfill` step makes.
pub mod ssc_facts_payments;
/// What the `ssc-facts-backfill` step's keyword reindex rebuilt.
pub mod keyword_reindex;
/// One progress report from the `ssc-facts-backfill` step's basis retrain.
pub mod retrain_progress;
/// The `ssc-facts-backfill` step's decisions and lines.
pub mod ssc_facts_convergence;
/// What the `ssc-facts-backfill` step returns.
pub mod ssc_facts_outcome;
/// The `ssc-facts-backfill` step's payments on an open estate.
pub(crate) mod ssc_facts_estate_payments;
/// The upgrade's hold on the resident daemon while it places the binary.
pub mod upgrade_agents_hold;
/// Runs the upgrade's place-and-converge body inside the daemon hold, when there is one.
mod under_agents_hold;
/// The error the hold returns when the daemon would not stop.
pub mod stop_refused;
/// How the upgrade tells its convergence child that it holds the daemon.
pub mod upgrade_agents_held;
/// The arguments the upgrade gives its convergence child.
pub mod convergence_child_arguments;
/// The `--converge-only` child process the upgrade re-executes in the installed binary.
mod convergence_child_command;
/// The process-wide flag that says an upgrade hold has the daemon stopped.
pub mod agents_held_by_upgrade;
/// The hold on this platform's service manager.
pub(crate) mod upgrade_agents_hold_platform;
/// The span-encode batch function `upgrade` runs.
pub mod span_encode_backfill;
mod pending_notice_line;
mod names_recall_key;
mod unencrypted_creation;
mod requested_posture;
mod declared_posture_refusal;
pub mod unlock;
pub(crate) mod wall_now_millis;

pub use pending_notice_line::pending_notice_line;
pub(crate) use names_recall_key::names_recall_key;

/// Routes a parsed command to its implementation and returns that command's exit code.
///
/// Before routing, it records the ONNX Runtime library that `recall_compression.ort_library`
/// names in the configuration directory, so every dispatched command starts with that path.
/// This covers estate opens without the serve host and the span-encode backfill's direct
/// encoder build. A later serve or dream host call whose settings name `ort_library` replaces
/// the recorded path until a runtime loads; recording it loads no library. Version and help are
/// answered in `main` and never reach this function.
pub fn dispatch(command: Command) -> ExitCode {
    aria_mcp::runtime::configure_onnx_runtime_from_settings(Some(
        &genius_locus_kit::EstateCatalog::configuration_directory(),
    ));
    match command {
        Command::Serve { db, http, frozen, in_memory, mount } => serve::run(db, http, frozen, in_memory, mount),
        Command::Install {
            target, location, yes, grant_permissions, no_permissions, no_mgr, no_daemon, vault_on, depth, db, no_encrypt,
        } => install::run(target, location, yes, grant_permissions, no_permissions, no_mgr, no_daemon, vault_on, depth, db, no_encrypt),
        Command::Uninstall {
            target,
            location,
            yes,
            purge,
        } => uninstall::run(target, location, yes, purge),
        Command::Db(sub) => db::run(sub),
        Command::Preference(sub) => preference::run(sub),
        Command::Facts(sub) => facts::run(sub),
        Command::RecallEffort { value, db } => recall_settings::run(recall_settings::RecallSettingKind::Effort, value, db),
        Command::JevJudge { judge, key_stdin, clear_key, allow_plaintext_key, db } => jev_judge::run(judge, key_stdin, clear_key, allow_plaintext_key, db),
        Command::CandidatePick { value, db } =>
            recall_settings::run(recall_settings::RecallSettingKind::CandidatePick, value, db),
        Command::Models(sub) => models::run(sub),
        Command::Status => status::run(),
        Command::Query { verb, db, json, args } => query::run(verb, db, json, args),
        Command::BotLink { sub, http, db } => botlink::run(sub, http, db),
        Command::Proxy { daemon_url } => proxy::run(daemon_url),
        Command::Drain { db } => drain::run(db),
        Command::Reindex { lane, db } => reindex::run(lane, db),
        Command::Dream { db } => dream::run(db),
        Command::Upgrade { from, db, check, yes, no_restart, converge_only, backfill_only } => {
            upgrade::run(from, db, check, yes, no_restart, converge_only, backfill_only)
        }
        // sensitivity unlock / lock.
        Command::Unlock { tier } => {
            // The port is always resolved via the standard daemon-port-file
            // mechanism; unlock always targets the active estate's daemon.
            let data_dir = genius_locus_kit::EstateCatalog::configuration_directory();
            ExitCode::from(unlock::run_unlock(&tier, &data_dir) as u8)
        }
        Command::Lock => ExitCode::from(unlock::run_lock() as u8),
        Command::ManagerLane { sub: crate::cli::ManagerLaneSub::Setup } => manager_lane_setup::run(),
        // Feature toggles (enable/disable harness-memory, memory-tool).
        Command::Enable { feature, yes, ingest_all } => {
            enable::run_enable(&feature, yes, ingest_all)
        }
        Command::Disable { feature, yes, restore_all, no_restore } => {
            enable::run_disable(&feature, yes, restore_all, no_restore)
        }
        // PreToolUse capture hook entry point (called by the hook script installed
        // at ~/.mootx01/hooks/capture-harness-memory.sh).
        Command::HookCapture => enable::run_hook_capture(),
        Command::CodexHook { event } => codex_memory::run_hook(&event),
        Command::CodexMemoryDoctor => codex_memory::run_doctor(),
        Command::CodexMemoryImportChronicle { yes } => codex_memory::run_import_chronicle(yes),
        // Version/Help/HelpFor are handled in main before dispatch.
        Command::Version | Command::Help | Command::HelpFor(_) => {
            unreachable!("handled in main")
        }
    }
}
