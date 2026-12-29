/// The path a served SQLite directory is compared by: canonical, so a symlink or
/// a second spelling of one directory compares equal to it. A directory that
/// cannot be resolved (it does not exist yet) compares by the path as given.
pub(super) fn served_directory_key(directory: &std::path::Path) -> std::path::PathBuf {
    std::fs::canonicalize(directory).unwrap_or_else(|_| directory.to_path_buf())
}
