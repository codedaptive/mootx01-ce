use std::path::Path;
use std::process::ExitCode;

use super::{installer, mootai_compile_run, run_ort_library, settings_directory, InstallOutcome, ModelsManifest};
use crate::cli::ModelsCommand;
use crate::exit;

pub fn run(command: ModelsCommand) -> ExitCode {
    match command {
        ModelsCommand::Install { id, manifest, db } => run_install(id, manifest, db),
        ModelsCommand::OrtLibrary { path } =>
            run_ort_library(&genius_locus_kit::EstateCatalog::configuration_directory(), Path::new(&path)),
    }
}

fn run_install(id: Option<String>, manifest: Option<String>, db: Option<String>) -> ExitCode {
    let refuse = |reason: String| format!("mootx01 models install: {reason}");
    let result = (|| -> Result<(Vec<InstallOutcome>, Vec<String>), String> {
        let catalog = crate::core::estate_open::catalog(db.as_deref()).map_err(refuse)?;
        let settings_dir = settings_directory(catalog.active());
        let location = match manifest {
            Some(location) => location,
            None => ModelsManifest::default_path(&std::env::current_exe().map_err(|e| refuse(e.to_string()))?).display().to_string(),
        };
        let models = ModelsManifest::load(&location).map_err(refuse)?;
        let mut installer = installer(&settings_dir);
        installer.compile = Some(mootai_compile_run(std::env::current_exe()));
        Ok(match id {
            Some(id) => {
                let entry = models.packages.iter().find(|p| p.id == id)
                    .ok_or_else(|| refuse(format!("the models manifest names no package {id}")))?;
                let outcome = match installer.install(entry, None) {
                    InstallOutcome::Skipped { id, reason } => InstallOutcome::Refused { id, reason },
                    outcome => outcome,
                };
                let line = installer.line_after(&outcome, entry, None);
                (vec![outcome], vec![line])
            }
            None => {
                let outcomes = installer.install_defaults(&models);
                let lines = installer.lines_after_defaults(&outcomes, &models);
                (outcomes, lines)
            }
        })
    })();
    match result {
        Ok((outcomes, lines)) => {
            for line in &lines { println!("{line}"); }
            if outcomes.iter().all(InstallOutcome::succeeded) { ExitCode::from(exit::OK) } else { ExitCode::from(exit::FAILURE) }
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(exit::FAILURE)
        }
    }
}
