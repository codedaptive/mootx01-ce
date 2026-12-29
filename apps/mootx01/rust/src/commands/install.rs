//! commands/install.rs — §4.2: wire mootx01 into MCP clients.
//!
//! Pipeline per selected client: backup existing config (§4.2 backups) →
//! format-dispatched merge (JSON / TOML / Continue-YAML / Hermes shared YAML) →
//! optional permissions grant for Claude Code (only when --grant-permissions is
//! explicitly passed) → summary.

use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::ExitCode;

use crate::cli::{ExistingDbArg, InstallDepthArg, Location};
use crate::core::clients::{self, join_rel};
use crate::core::depth::{self, DepthOutcome, InstallDepth, ProcessClaudeCliRunner};
use crate::core::desktop_ext;
use genius_locus_kit_migrations as manifest_refresh;

use crate::core::{merge, permissions};
use crate::exit;
use crate::core::home_dir::home_dir;

mod apply_replace;
mod daemon_url;
mod db_decision;
mod decide_existing_db;
mod dedupe_one;
mod default_estate_posture;
mod estate_exists;
mod estate_file_can_be_read;
mod handle_existing_database;
mod install_one;
mod install_one_with_transport;
mod off_declaration_line;
mod prompt_depth;
mod record_no_encrypt_choice;
mod reject_if_daemon_alive;
mod replace_stale_plaintext_declaration;
mod replace_stale_plaintext_declaration_with_refresh;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod report_registration;
mod resolve_targets;
mod should_skip_direct_wiring;
mod stale_plaintext_declaration_error;
mod stale_plaintext_declaration_error_display;
mod system_trash;
mod trash_mgr_store;
mod trash_path;

pub(crate) use system_trash::system_trash;
pub use trash_path::TrashPath;

pub(crate) use apply_replace::apply_replace;
pub(crate) use db_decision::DbDecision;
pub(crate) use decide_existing_db::decide_existing_db;
pub(crate) use estate_exists::estate_exists;
pub(crate) use estate_file_can_be_read::estate_file_can_be_read;
pub(crate) use resolve_targets::resolve_targets;
pub(crate) use trash_mgr_store::trash_mgr_store;

use daemon_url::daemon_url;
use dedupe_one::dedupe_one;
use default_estate_posture::default_estate_posture;
use handle_existing_database::handle_existing_database;
use install_one::install_one;
use install_one_with_transport::install_one_with_transport;
use off_declaration_line::OFF_DECLARATION_LINE;
use prompt_depth::prompt_depth;
use record_no_encrypt_choice::record_no_encrypt_choice;
use reject_if_daemon_alive::reject_if_daemon_alive;
use replace_stale_plaintext_declaration::replace_stale_plaintext_declaration;
use replace_stale_plaintext_declaration_with_refresh::replace_stale_plaintext_declaration_with_refresh;
#[cfg(any(target_os = "linux", target_os = "windows"))]
use report_registration::report_registration;
use should_skip_direct_wiring::should_skip_direct_wiring;
use stale_plaintext_declaration_error::StalePlaintextDeclarationError;
use crate::commands::wall_now_millis::wall_now_millis;

pub fn run(
    target: Option<Vec<String>>,
    location: Location,
    yes: bool,
    grant_permissions: bool,
    no_permissions: bool,
    no_mgr: bool,
    no_daemon: bool,
    vault_on: bool,
    depth_arg: Option<InstallDepthArg>,
    db_arg: Option<ExistingDbArg>,
    no_encrypt: bool,
) -> ExitCode {
    let home = home_dir();

    if let Err(e) = crate::core::estate_adoption::adopt_before_catalog_open() {
        eprintln!("{e}");
        return ExitCode::from(exit::FAILURE);
    }
    if let Err(failure) = super::upgrade::run_pre_catalog_estate_steps(wall_now_millis()) {
        println!("  ✗ {failure}");
        return ExitCode::from(exit::FAILURE);
    }

    let active = match crate::core::estate_open::catalog(None) {
        Ok(catalog) => catalog.active().clone(),
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(exit::FAILURE);
        }
    };
    if let Err(e) = persistence_kit::check_pre_encryption_orphan(&active.database_path()) {
        eprintln!("mootx01: {e}");
        return ExitCode::from(exit::FAILURE);
    }

    let registry = clients::supported();

    let selected = match resolve_targets(
        &registry,
        target,
        yes,
        std::io::stdin().is_terminal(),
        &home,
        &mut std::io::stdin().lock(),
        &mut std::io::stdout(),
    ) {
        Ok(s) => s,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(exit::FAILURE);
        }
    };
    // Existing-database disposition (reinstall contract): resolved BEFORE any
    // wiring so a 'replace' that cannot proceed (daemon running, trash
    // failure) aborts the install with nothing half-done.
    if let Err(code) = handle_existing_database(db_arg, yes) {
        return code;
    }

    // Seed the product settings file (`config.json`) with the computed default
    // stats-store path when the key is absent: the install routine's first
    // step, run here as well so an install that selects no client still seeds
    // it. Idempotent: the routine's own run later writes nothing (R6).
    // Placed after the DB abort gate and before the nothing-selected return.
    super::install_convergence::seed_settings_defaults(&moot_product_identity::storage::configuration_directory());

    // An install that selects no client places nothing beyond the settings:
    // it returns before the install routine (INSTALLER_INTERFACE § Install
    // routine). Nothing-selected check comes AFTER seeding so the setting is always
    // written on first install regardless of whether any client is wired.
    if selected.is_empty() {
        println!("Nothing selected.");
        return ExitCode::from(exit::OK);
    }

    {
        use persistence_kit::estate_migration::{detect_estate_file_state, EstateFileState};
        let active = match crate::core::estate_open::catalog(None) {
            Ok(catalog) => catalog.active().clone(),
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(exit::FAILURE);
            }
        };
        // The second guard site, on the record read above. A replace can leave
        // an aside beside an absent or zero-length canonical file, and the posture write must not
        // follow it: a manifest written beside an orphan makes the next serve refuse
        // an estate the install just configured. `apply_replace` trashes the aside
        // with the estate, but it skips any path `exists()` reports absent (a dangling
        // aside link, for one), and this guard still sees that link.
        if let Err(e) = persistence_kit::check_pre_encryption_orphan(&active.database_path()) {
            eprintln!("mootx01: {e}");
            return ExitCode::from(exit::FAILURE);
        }
        let estate = active.database_path();
        if no_encrypt {
            match detect_estate_file_state(&estate) {
                EstateFileState::Absent | EstateFileState::Empty => {
                    match record_no_encrypt_choice(&active, wall_now_millis()) {
                        Ok(lines) => lines.iter().for_each(|line| println!("{line}")),
                        Err(e) => {
                            eprintln!("{e}");
                            return ExitCode::from(exit::FAILURE);
                        }
                    }
                }
                EstateFileState::Plaintext => {
                    println!("Estate encryption: already unencrypted; --no-encrypt has nothing to change.");
                }
                EstateFileState::Ciphertext => {
                    // Refuse to imply that --no-encrypt decrypts an existing
                    // estate. It does not, and there is deliberately no path
                    // that does.
                    // The classifier answers ciphertext both for a header it read
                    // and did not match, and for a path it could not read at all.
                    // Only the first is an encrypted estate, so the wording asks
                    // the probe.
                    if estate_file_can_be_read(&estate) {
                        println!("Estate encryption: the existing estate is already ENCRYPTED; --no-encrypt does not decrypt it and was ignored.");
                    } else {
                        println!("Estate encryption: the existing estate cannot be checked; --no-encrypt was ignored and nothing was changed.");
                    }
                }
            }
        } else {
            match default_estate_posture(
                &active,
                genius_locus_kit::estate_format::EstateFormatVersion::CURRENT,
                || persistence_kit::InstallKeyBackup::platform_default().map_err(|e| e.to_string()),
                wall_now_millis(),
            ) {
                Ok(Some(line)) => println!("{line}"),
                Ok(None) => {}
                Err(line) => {
                    eprintln!("{line}");
                    return ExitCode::from(exit::FAILURE);
                }
            }
        }
    }

    // Resolve the global integration depth (§4.4). Precedence:
    //   --mode flag (honored in silent and guided modes)
    //   → --yes default (plugin, no prompt)
    //   → guided depth prompt (after the picker, before apply)
    //   → default (plugin) when non-interactive.
    let requested_depth = match depth_arg {
        Some(InstallDepthArg::Server) => InstallDepth::Server,
        Some(InstallDepthArg::Skills) => InstallDepth::Skills,
        Some(InstallDepthArg::Plugin) => InstallDepth::Plugin,
        None if yes => InstallDepth::DEFAULT,
        None => prompt_depth(),
    };
    // A plugin can own its own MCP connection and route through the resident
    // daemon. Direct stdio installs therefore stop at the skills ceiling; the
    // client config written below remains the connection owner.
    let depth = if no_daemon && requested_depth == InstallDepth::Plugin {
        println!("Direct stdio requested: using skills depth instead of a connection-owning plugin.");
        InstallDepth::Skills
    } else {
        requested_depth
    };

    let binary_path = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "mootx01".to_string());
    let daemon_url = daemon_url();

    // Process each selected client in order. Clients without a config path on
    // this platform (None from config_path) are each handled by install_one,
    // which prints a "not available" skip message.
    let mut wired = Vec::new();
    let mut skipped = Vec::new();
    // Client ids whose MCP wiring succeeded — depth payload applies only to these.
    let mut wired_ids: Vec<&'static str> = Vec::new();

    for client in &selected {
        // A plugin owns the connection only when installed AND enabled in
        // that client's files. Keep direct wiring for disabled or absent
        // plugins, and honor an explicit direct-stdio install (--no-daemon).
        if should_skip_direct_wiring(client.id, &home, no_daemon) {
            match dedupe_one(client, &home, location) {
                Ok(merge::JsonOwnershipOutcome::NotPresent) => {}
                Ok(merge::JsonOwnershipOutcome::Removed) => println!(
                    "  ⓘ {}: removed a stale direct mootx01 entry — the plugin now owns the connection",
                    client.display_name
                ),
                Ok(merge::JsonOwnershipOutcome::RetainedForeign { reason, path }) => println!(
                    "  ⚠ {}: a non-default mootx01 entry at {} ({reason}) was left untouched — inspect it by hand",
                    client.display_name,
                    path.display()
                ),
                Err(e) => eprintln!(
                    "  ✗ {}: could not check for a competing direct entry: {e}",
                    client.display_name
                ),
            }
            println!(
                "  ⓘ MOOTx01 plugin already installed — {} connects through it; skipping direct wiring.",
                client.display_name
            );
            // Only direct wiring is skipped: the working plugin connection
            // still reaches the depth pass to rematerialize its package and
            // refresh any stranded cache.
            wired.push(client.display_name);
            wired_ids.push(client.id);
            continue;
        }
        let install_result = if no_daemon {
            install_one_with_transport(
                client,
                &home,
                &binary_path,
                &daemon_url,
                location,
                true,
                !vault_on,
            )
        } else {
            install_one(client, &home, &binary_path, &daemon_url, location)
        };
        match install_result {
            Ok(Some(p)) => {
                println!("  ✓ wired {} ({})", client.display_name, p.display());
                wired.push(client.display_name);
                wired_ids.push(client.id);
            }
            Ok(None) => skipped.push(client.display_name),
            Err(e) => {
                eprintln!("  ✗ {}: {e}", client.display_name);
                skipped.push(client.display_name);
            }
        }
    }

    // Integration depth (§4.4): server = MCP only (done above); skills/plugin
    // add the canonical SKILL.md / pre-generated package per client. The depth
    // is a target — each client gets the most it supports, and any plugin→skills
    // fallback is reported (the §4.4 ceiling). Applied to every client whose MCP
    // wiring succeeded — direct OR plugin-owned. A plugin-owned connection is
    // not a reason to skip this pass.
    if depth != InstallDepth::Server {
        println!();
        println!("Integration depth: {}", depth.as_str());
        for client in &selected {
            if !wired_ids.contains(&client.id) {
                continue;
            }
            // vault_off = !vault_on: thread the vault posture into the plugin
            // installer so any command/stdio-shaped entry in the package (the
            // proxy-bridge fallback for a host whose schema cannot express
            // HTTP) inherits the correct env. HTTP-shaped entries are
            // untouched — the resident daemon carries the vault posture in
            // its own service-manager environment (`core::service`),
            // independent of this call.
            let result = if client.id == "codex" && depth == InstallDepth::Plugin
                && depth::codex_cli_home_matches(&home) {
                depth::apply_codex_plugin(&home, !vault_on, false, &depth::ProcessCodexCliRunner)
                    .map(|outcome| outcome.unwrap_or(DepthOutcome::Server))
            } else {
                depth::apply(client.id, depth, &home, !vault_on, &ProcessClaudeCliRunner)
            };
            match result {
                Ok(DepthOutcome::Server) => {
                    // Claude Desktop's "plugin" is a Desktop extension, not a
                    // file-drop payload. At plugin depth, install it
                    // programmatically (the same registry writes a .mcpb
                    // double-click makes). Other MCP-only hosts (continue, kiro)
                    // genuinely have no plugin surface.
                    if client.id == "claude-desktop" && depth == InstallDepth::Plugin {
                        match desktop_ext::install(
                            client,
                            &home,
                            &binary_path,
                            env!("CARGO_PKG_VERSION"),
                        ) {
                            Ok(true) => println!(
                                "  ✓ {}: extension installed → restart Claude Desktop to load it",
                                client.display_name
                            ),
                            Ok(false) => println!(
                                "  ⓘ {}: MCP server wired (Claude Desktop not detected — skipped extension)",
                                client.display_name
                            ),
                            Err(e) => eprintln!(
                                "  ⚠ {}: MCP server wired; extension install failed: {e}",
                                client.display_name
                            ),
                        }
                    } else if client.id == "claude-desktop" {
                        println!("  ⓘ {}: MCP server wired.", client.display_name);
                    } else {
                        println!(
                            "  ⓘ {}: server only (no skill/plugin payload for this client)",
                            client.display_name
                        );
                    }
                }
                Ok(DepthOutcome::Skills(path)) => {
                    println!("  ✓ {}: skill installed → {path}", client.display_name)
                }
                Ok(DepthOutcome::Plugin(path)) => {
                    println!("  ✓ {}: plugin installed → {path}", client.display_name)
                }
                Ok(DepthOutcome::PluginFellBackToSkills(path, reason)) => println!(
                    "  ✓ {}: skill installed (plugin → skills: {reason}) → {path}",
                    client.display_name
                ),
                Err(e) => eprintln!("  ✗ {}: depth install failed: {e}", client.display_name),
            }
        }
    }

    // Permissions (Claude Code settings) — §4.2, AIRA-INSTALL-P3 key.
    //
    //   default              → TIERED by verb semantics (permissions::classify):
    //                          reads, additive-unconfirmed writes and the
    //                          allowed memory edits allow, other changes to
    //                          existing state ask, destructive purges deny.
    //                          migrate_tiers moves an existing install's ask
    //                          entries onto the current default before
    //                          grant_tiered adds anything still
    //                          missing; both write BOTH the direct
    //                          (mcp__mootx01__) and plugin
    //                          (mcp__plugin_mootx01_memory__) namespaces —
    //                          a rule under only one matches zero calls made
    //                          through the other Claude Code connection.
    //   --grant-permissions  → every tool into allow (explicit opt-in).
    //   --no-permissions     → write nothing (guaranteed no-write for scripts).
    if !no_permissions && selected.iter().any(|c| c.id == "claude-code") {
        // join_rel produces native separators on every platform (backslash on
        // Windows, forward-slash on POSIX) — home.join(".claude/settings.json")
        // would leave a mixed path on Windows.
        let settings = match location {
            Location::Global => join_rel(&home, ".claude/settings.json"),
            Location::Local => PathBuf::from(".claude").join("settings.json"),
        };
        if grant_permissions {
            match depth::backup_existing(&settings)
                .map_err(merge::MergeError::from)
                .and_then(|_| permissions::grant(&settings))
            {
                Ok(added) if added > 0 => {
                    println!("  ✓ granted {added} tool permissions ({})", settings.display())
                }
                Ok(_) => println!("  ✓ tool permissions already granted"),
                Err(e) => eprintln!("  ✗ permissions: {e}"),
            }
        } else {
            // Move any ask entry from a prior install onto the current
            // classification before adding whatever is still missing.
            // grant_tiered only adds absent entries, so without this a
            // stale ask entry would persist.
            match depth::backup_existing(&settings)
                .map_err(merge::MergeError::from)
                .and_then(|_| permissions::migrate_tiers(&settings))
            {
                Ok(moved) if moved > 0 => {
                    println!("  ✓ Re-tiered {moved} existing ARIA tool permission(s) to the current default")
                }
                Ok(_) => {}
                Err(e) => eprintln!("  ✗ permissions migration: {e}"),
            }
            match permissions::grant_tiered(&settings) {
                Ok((a, k, d)) if a + k + d > 0 => println!(
                    "  ✓ Claude Code tool permissions: {a} allowed (reads, new-content writes and memory edits), {k} ask (other changes to existing state), {d} denied (destructive) — edit in {}",
                    settings.display()
                ),
                Ok(_) => {}
                Err(e) => eprintln!("  ✗ permissions: {e}"),
            }
        }
    }

    // The install routine `mootx01 upgrade` also runs (`install_convergence`):
    // config defaults, the required model packages in the share slot beside
    // this binary (copied from a release payload beside it when its copy
    // verifies, else fetched and verified; then the model notices file from a
    // release payload), plugin packages of hosts that
    // already have one (the hosts this install just wired are skipped,
    // whatever depth was asked), and the permission tiers unless --no-permissions. It runs
    // BEFORE the services are registered below, so the daemon starts with the
    // models in place; no restart (the registration starts the services).
    {
        let binary = std::path::PathBuf::from(&binary_path);
        let options = super::install_convergence::Options {
            restart_agents: false,
            migrate_permissions: !no_permissions,
            // Every host this install wired is left to the choice made here
            // (its depth pass, or no plugin work at server depth).
            skip_plugin_hosts: wired_ids.iter().map(|id| id.to_string()).collect(),
        };
        let steps = super::install_convergence::ProductionSteps {
            home: home.clone(),
            payload_dirs: super::payload_dirs_beside::payload_dirs_beside(&binary),
            binary,
        };
        super::install_convergence::run(&options, &steps, || true);
    }

    // Service registration (§6). Linux: systemd user units. Windows: Task
    // Scheduler via PowerShell cmdlets. Other platforms have no registration here.
    #[cfg(target_os = "linux")]
    {
        use crate::core::service;
        if !no_daemon {
            // vault_on baked into the unit's Environment= block so the resident
            // daemon reads MOOTX01_VAULT without it being set in the shell. The
            // daemon finds its estate through the catalog in the platform
            // configuration directory, so no data-directory value travels in
            // the unit.
            let unit = service::daemon_unit(&binary_path, vault_on);
            report_registration("daemon", service::register(&home, service::DAEMON_UNIT, &unit));
        }
        if !no_mgr {
            let mgr_binary = std::path::Path::new(&binary_path)
                .parent()
                .map(|d| d.join("moot-mgr"))
                .filter(|p| p.exists());
            match mgr_binary {
                Some(mgr) => {
                    let token = service::random_token();
                    let unit = service::mgr_unit(&mgr.display().to_string(), &token);
                    report_registration("moot-mgr", service::register(&home, service::MGR_UNIT, &unit));
                }
                None => println!(
                    "  skipping moot-mgr service (no moot-mgr binary beside mootx01)"
                ),
            }
        }
    }
    #[cfg(target_os = "windows")]
    {
        use crate::core::service;
        if !no_daemon {
            // vault_on baked into the cmd wrapper as `set MOOTX01_VAULT=...&&`
            // so the resident daemon reads MOOTX01_VAULT at launch. The daemon
            // finds its estate through the catalog in the platform configuration
            // directory, so no data-directory value travels in the task.
            let (exe, arg) = service::daemon_task_command(&binary_path, vault_on);
            report_registration("daemon", service::register_task(service::DAEMON_TASK, &exe, &arg));
        }
        if !no_mgr {
            let mgr_binary = std::path::Path::new(&binary_path)
                .parent()
                .map(|d| d.join("moot-mgr.exe"))
                .filter(|p| p.exists());
            match mgr_binary {
                Some(mgr) => {
                    let token = service::random_token();
                    if let Err(e) = service::write_mgr_control_token(&token) {
                        report_registration("moot-mgr", service::RegisterOutcome::Failed(e));
                    } else {
                        let (exe, arg) = service::mgr_task_command(&mgr.display().to_string(), &token);
                        report_registration("moot-mgr", service::register_task(service::MGR_TASK, &exe, &arg));
                    }
                }
                None => println!(
                    "  skipping moot-mgr service (no moot-mgr binary beside mootx01)"
                ),
            }
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    if !no_daemon || !no_mgr {
        println!(
            "  (service registration pending on this platform — run \
             `mootx01 serve --http auto` to start the daemon manually)"
        );
    }

    if !skipped.is_empty() {
        println!("Skipped: {}.", skipped.join(", "));
    }
    if !wired.is_empty() {
        println!("Done. Restart your clients to pick up the new server.");
    }

    // Vault posture disclosure: inform the user of the vault surface state so
    // they can make an informed security choice. Always printed.
    println!();
    if vault_on {
        println!("Vault (import/export to disk) is ON by default.");
        println!("  For a more secure position: mootx01 install --vault-off  # disables import/export");
    } else {
        println!("Vault (import/export to disk) is OFF.");
        println!("  To re-enable: mootx01 install --vault-on");
    }

    ExitCode::from(exit::OK)
}

#[cfg(test)]
mod tests;
