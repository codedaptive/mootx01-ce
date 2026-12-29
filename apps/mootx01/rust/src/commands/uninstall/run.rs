use std::io::{self, IsTerminal};
use std::path::Path;
use std::process::ExitCode;

use crate::cli::Location;
use crate::core::clients::{self, McpClient};
use crate::core::{depth, merge, permissions};
use crate::exit;
use genius_locus_kit::EstateCatalog;

use super::{claude_settings_paths, inside_tree_stop, pick_wired, remove_install_tree, remove_one, remove_user_data, removed_paths, teardown, wired_clients};

pub fn run(
    target: Option<Vec<String>>,
    location: Option<Location>,
    yes: bool,
    purge: bool,
) -> ExitCode {
    let home = crate::core::home_dir::home_dir();
    let registry = clients::supported();

    let explicit_target_given = target.as_ref().map(|_| ());
    let selected: Vec<McpClient> = match target {
        Some(ids) => match super::super::install::resolve_targets(
            &registry,
            Some(ids),
            false,
            false,
            &home,
            &mut std::io::stdin().lock(),
            &mut std::io::stdout(),
        ) {
            Ok(s) => s,
            Err(msg) => {
                eprintln!("{msg}");
                return ExitCode::from(exit::FAILURE);
            }
        },
        None => wired_clients(&registry, &home, Path::new("."), location),
    };

    if explicit_target_given.is_none() {
        if let Some(refusal) = inside_tree_stop() {
            eprintln!("{refusal}");
            return ExitCode::from(exit::FAILURE);
        }
    }

    if selected.is_empty() && !purge {
        println!("Nothing to uninstall — no wired clients found.");
        return ExitCode::from(exit::OK);
    }

    let selected = if explicit_target_given.is_none() && !selected.is_empty() {
        let picked = pick_wired(&registry, selected, yes, io::stdin().is_terminal(), &mut io::stdin().lock(), &mut io::stdout());
        if picked.is_empty() {
            println!("No clients selected.");
            return ExitCode::from(exit::OK);
        }
        picked
    } else {
        selected
    };

    let full_uninstall = explicit_target_given.is_none();
    teardown(&home, full_uninstall, &mut io::stdout(), || {
        for client in &selected {
            match remove_one(client, &home, location) {
                Ok(true) => println!(
                    "  ✓ removed from {} ({})",
                    client.display_name,
                    removed_paths(client, &home, location).join(", ")
                ),
                Ok(false) => println!("  - {} was not wired", client.display_name),
                Err(e) => eprintln!("  ✗ {}: {e}", client.display_name),
            }
        }

        if selected.iter().any(|c| c.id == "claude-code") {
            for settings in claude_settings_paths(&home, location) {
                match depth::backup_existing(&settings)
                    .map_err(merge::MergeError::from)
                    .and_then(|_| permissions::revoke(&settings))
                {
                    Ok(n) if n > 0 => {
                        println!("  ✓ revoked {n} tool permissions ({})", settings.display())
                    }
                    Ok(_) => {}
                    Err(e) => eprintln!("  ✗ permissions {}: {e}", settings.display()),
                }
            }
        }

        #[cfg(target_os = "linux")]
        {
            if full_uninstall {
                use crate::core::service;
                for unit in [service::DAEMON_UNIT, service::MGR_UNIT] {
                    match service::unregister(&home, unit) {
                        Ok(true) => println!("  ✓ {unit} unregistered"),
                        Ok(false) => {}
                        Err(e) => eprintln!("  ✗ {unit}: {e}"),
                    }
                }
            }
        }
        #[cfg(target_os = "windows")]
        {
            if full_uninstall {
                use crate::core::service;
                for task in [service::DAEMON_TASK, service::MGR_TASK] {
                    match service::unregister_task(task) {
                        Ok(true) => println!("  ✓ task {task} unregistered"),
                        Ok(false) => {}
                        Err(e) => eprintln!("  ✗ task {task}: {e}"),
                    }
                }
                service::stop_processes();
            }
        }

        if full_uninstall {
            println!("{}", remove_install_tree(EstateCatalog::install_tree().as_deref(), &mut io::stderr()));
            return remove_user_data(purge, yes);
        }
        if purge {
            eprintln!("--purge requires a full uninstall (drop --target).");
            return ExitCode::from(exit::FAILURE);
        }
        ExitCode::from(exit::OK)
    })
}
