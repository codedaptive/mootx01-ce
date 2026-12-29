//! Installs the process's mootai child without printing, so each caller
//! decides whether and how to report a failure.

/// Installs the mootai child this host runs its models through, from the
/// settings in `config_dir` (the product configuration directory when `None`).
///
/// `Ok(())` when a child is already installed or this call installed one;
/// `Err(reason)` when no child could be built, with nothing installed, so the
/// next call tries again. The child is the `mootai` the installed share
/// carries, started as `mootai serve`. Its `mootai.*` limits come from the
/// settings of the first successful install: a later call returns before it
/// reads its own settings. Prints nothing.
pub(crate) fn try_configure_mootai_child(config_dir: Option<&std::path::Path>) -> Result<(), String> {
    if crate::process_model_runtime::mootai_child().is_some() {
        return Ok(());
    }
    let owned;
    let dir: &std::path::Path = match config_dir {
        Some(dir) => dir,
        None => { owned = moot_product_identity::storage::configuration_directory(); &owned }
    };
    let settings = moot_product_identity::settings::load(dir);
    let current = std::env::current_exe().map_err(|error| error.to_string())?;
    let (executable, limits) = super::mootai_child_configuration(&settings, &current);
    let child = model_runtime_kit::mootai_child::MootAIChild::new(executable, vec!["serve".into()], limits, None)
        .map_err(|error| error.to_string())?;
    crate::process_model_runtime::set_mootai_child(child);
    Ok(())
}
