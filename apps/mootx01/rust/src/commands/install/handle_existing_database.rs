use std::io::{self, Write};
use std::process::ExitCode;

use crate::cli::ExistingDbArg;
use genius_locus_kit::EstateCatalog;

use crate::commands::replaceable_estate_files::replaceable_estate_files;
use crate::exit;

use super::{apply_replace, decide_existing_db, estate_exists, reject_if_daemon_alive, system_trash, DbDecision};
use crate::commands::read_answer_line::read_answer_line;

pub(super) fn handle_existing_database(flag: Option<ExistingDbArg>, yes: bool) -> Result<(), ExitCode> {
    use std::io::IsTerminal;
    let mut catalog = crate::core::estate_open::catalog(None).map_err(|e| {
        eprintln!("  ✗ {e}");
        ExitCode::from(exit::FAILURE)
    })?;
    let Some(record) = catalog.record_named(EstateCatalog::DEFAULT_NAME).cloned() else {
        return Ok(());
    };
    let configuration = EstateCatalog::configuration_directory();
    if !estate_exists(&record.database_path()) {
        return Ok(());
    }
    let interactive = io::stdin().is_terminal();
    let decision = decide_existing_db(
        flag,
        yes,
        interactive,
        || {
            println!("\nAn existing MOOTx01 estate was found at {}.", record.directory.display());
            print!("Reuse it, or replace it with a fresh one? [reuse/replace] (reuse): ");
            let _ = io::stdout().flush();
            let line = read_answer_line(&mut io::stdin().lock());
            line.trim().eq_ignore_ascii_case("replace")
        },
        || {
            println!("WARNING: replacing DESTROYS the current default estate and moot-mgr history.");
            println!("They will be moved to {} (recoverable until you empty it).", super::super::uninstall::trash_name());
            print!("Type 'yes' to confirm: ");
            let _ = io::stdout().flush();
            let line = read_answer_line(&mut io::stdin().lock());
            line.trim() == "yes"
        },
    );
    match decision {
        DbDecision::Untouched(reason) => {
            println!("  ⓘ {reason}");
            Ok(())
        }
        DbDecision::Aborted => {
            println!("Aborted — nothing was installed or removed.");
            Err(ExitCode::from(exit::FAILURE))
        }
        DbDecision::Reuse => {
            reject_if_daemon_alive("reusing the estate resets the moot-mgr history store")?;
            super::super::adopt_reused_estate::adopt_reused_estate(&mut catalog, &record, &configuration, &system_trash())
                .map_err(|e| {
                    eprintln!("  ✗ Could not adopt the existing estate: {e}");
                    ExitCode::from(exit::FAILURE)
                })?;
            println!("  ✓ Existing estate adopted as the default estate; moot-mgr history reset.");
            Ok(())
        }
        DbDecision::Replace => {
            reject_if_daemon_alive("replacing the estate")?;
            apply_replace(&replaceable_estate_files(&record), &configuration, &system_trash())
                .and_then(|()| catalog.activate(&record.name).map_err(|e| e.to_string()))
                .map_err(|e| {
                    eprintln!("  ✗ Could not replace the estate: {e}");
                    ExitCode::from(exit::FAILURE)
                })?;
            println!(
                "  ✓ Previous estate moved to {}; a fresh estate will be created on first serve.",
                super::super::uninstall::trash_name()
            );
            Ok(())
        }
    }
}
