use std::path::Path;
use std::process::ExitCode;

use crate::commands::ort_library::set_ort_library;
use crate::exit;

pub fn run_ort_library(settings_dir: &Path, library: &Path) -> ExitCode {
    match set_ort_library(settings_dir, library) {
        Ok(outcome) => {
            println!("{}", outcome.line(library));
            ExitCode::from(exit::OK)
        }
        Err(error) => {
            eprintln!("mootx01 models ort-library: {error}");
            ExitCode::from(exit::FAILURE)
        }
    }
}
