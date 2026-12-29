use super::*;

/// The private files the pass restricts: the sensitivity hashes file in the
/// configuration directory first, then each estate directory's install key, in
/// the order the estates are given.
#[cfg_attr(all(not(windows), not(test)), expect(dead_code, reason = "only the Windows pass reads the paths"))]
pub(crate) fn private_file_paths(config_dir: &Path, estate_dirs: &[PathBuf]) -> Vec<PathBuf> {
    std::iter::once(crate::core::sensitivity_hashes::hashes_path(config_dir))
        .chain(estate_dirs.iter().map(|dir| persistence_kit::install_key_path(dir)))
        .collect()
}
