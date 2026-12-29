use super::*;

/// Install every `default` package of the shipped models manifest
/// (`models.json` in the installed share, `ModelsManifest::default_path`) whose package is absent or was placed
/// from another tarball, and write its `fact_extraction` keys
/// (`models::ModelPackageInstaller::install_defaults`), into the settings
/// directory `serve` reads (the estate's own directory for a transient estate,
/// the configuration directory otherwise). It runs before the template fact
/// re-projection, so a newly installed finder package's library re-projects in
/// the same upgrade. It never opens the estate. With no manifest shipped it
/// reports so and passes.
///
/// Returns success when every package installed, was already installed, or is
/// for the other port's runtime. The route retains its existing failure policy.
pub(super) fn run_model_packages_install(record: &EstateRecord) -> StepResult {
    let executable = match std::env::current_exe() {
        Ok(executable) => executable,
        Err(e) => {
            println!("  ✗ model packages: the mootx01 executable could not be resolved: {e}");
            return Err(StepCause::owner_display(e));
        }
    };
    let settings = super::super::models::settings_directory(record);
    let mut installer = super::super::models::installer(&settings);
    installer.compile = Some(super::super::models::mootai_compile_run(Ok(executable.clone())));
    let (succeeded, lines) = super::super::models::install_shipped_defaults(&installer, &executable);
    for line in lines { println!("  {line}"); }
    if succeeded { Ok(()) } else { Err(StepCause::refused("model package installation reported failure")) }
}
