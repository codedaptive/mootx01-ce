use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use genius_locus_kit::EstateCatalog;

use crate::core::prompt_answer::PromptAnswer;
use crate::exit;

use super::{data_inventory, data_trash_targets, decide_data_removal, external_estate_files, trash_name, DataDecision};
use crate::commands::install::{system_trash, TrashPath};
use crate::commands::read_answer_line::read_answer_line;

/// Offer/confirm/trash every registered estate and the configuration
/// directory. See the `uninstall` module doc for the policy; `decide_data_removal` holds
/// the testable matrix. The inventory
/// is the catalog's: a missing or unreadable catalog means no estates to
/// report, and the directory is offered on the strength of the mgr store
/// alone.
pub(super) fn remove_user_data(purge: bool, yes: bool) -> ExitCode {
    use std::io::IsTerminal;
    let data = EstateCatalog::configuration_directory();
    let records = EstateCatalog::load().map(|c| c.records().to_vec()).unwrap_or_default();
    let default_database = records
        .iter()
        .find(|r| r.name == EstateCatalog::DEFAULT_NAME)
        .map(|r| r.database_path());
    let named_databases: Vec<PathBuf> = records
        .iter()
        .filter(|r| r.name != EstateCatalog::DEFAULT_NAME)
        .map(|r| r.database_path())
        .collect();
    let registered_estate_files: Vec<PathBuf> = records
        .iter()
        .flat_map(crate::commands::replaceable_estate_files::replaceable_estate_files)
        .collect();
    let external_estate_files = external_estate_files(&data, &registered_estate_files);
    let Some(inventory) = data_inventory(default_database.as_deref(), &named_databases, &data) else {
        return ExitCode::from(exit::OK);
    };
    let interactive = io::stdin().is_terminal();
    let decision = decide_data_removal(
        purge,
        yes,
        interactive,
        || {
            println!("\nYour data is still in place at {}:", data.display());
            println!("  {inventory}");
            print_external_estate_files(&external_estate_files);
            print!("Remove it too? [y/N]: ");
            let _ = io::stdout().flush();
            let line = read_answer_line(&mut io::stdin().lock());
            PromptAnswer::yes_no(&line) == PromptAnswer::Yes
        },
        || {
            println!("WARNING: this DESTROYS all MOOTx01 memory data ({inventory}).");
            print_external_estate_files(&external_estate_files);
            println!("It will be moved to {} (recoverable until you empty it).", trash_name());
            print!("Type 'yes' to confirm: ");
            let _ = io::stdout().flush();
            let line = read_answer_line(&mut io::stdin().lock());
            line.trim() == "yes"
        },
    );
    match decision {
        DataDecision::Leave(reason) => {
            println!("  ⓘ {reason}: {}", data.display());
            ExitCode::from(exit::OK)
        }
        DataDecision::Aborted => {
            println!("Aborted — data left in place: {}", data.display());
            ExitCode::from(exit::FAILURE)
        }
        DataDecision::Trash => {
            let result = trash_data_directory(&data, &registered_estate_files, &system_trash());
            match result {
            Ok(()) => {
                println!("  ✓ All registered estate data moved to {}.", trash_name());
                ExitCode::from(exit::OK)
            }
            Err(e) => {
                eprintln!(
                    "  ✗ Could not move all registered estate data to {}: {e}\n    \
                     Some data may remain in place; the catalog move is attempted only after every external estate moves.",
                    trash_name()
                );
                ExitCode::from(exit::FAILURE)
            }
            }
        }
    }
}

/// Trash external estate files before the configuration directory, stopping at the first error.
pub(super) fn trash_data_directory(
    configuration: &Path,
    registered_estate_files: &[PathBuf],
    trash: &TrashPath,
) -> Result<(), String> {
    data_trash_targets(configuration, registered_estate_files)
        .iter()
        .try_for_each(|target| trash(target))
}

fn print_external_estate_files(files: &[PathBuf]) {
    if files.is_empty() {
        return;
    }
    println!("  External registered estate files:");
    for file in files {
        println!("    {}", file.display());
    }
}
