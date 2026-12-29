use super::ResidentHostConfig;

impl ResidentHostConfig {
    /// The private paths this config names, for the binary's fatal-line redaction
    /// (`crate::fatal_line`). Collect them before the config moves into a `ResidentHost`.
    ///
    /// The list: the manager's paths (`ManagerConfig::private_paths`), the estates
    /// directory (which also covers its `db.key`), the control socket, the identity
    /// folder, the port file when one is set, and the install key backup folder when it is
    /// a `Directory` (a Windows `Registry` backup names a registry subkey, not a path, and
    /// adds nothing). Then the user's home directory (`HOME`, else `USERPROFILE`, when set
    /// and non-empty): when `install_key_backup` is `None`, `start` resolves the product
    /// backup location under it, and that path is not in this config. Last, for each of
    /// those that exists, its `std::fs::canonicalize` form when that differs, because an
    /// error can print the resolved form (on macOS `/tmp` and `/var` resolve under
    /// `/private`).
    pub fn private_paths(&self) -> Vec<String> {
        let mut paths = self.manager.private_paths();
        paths.push(self.estates_directory.clone());
        paths.push(self.control_socket_path.clone());
        paths.push(self.identity_folder.to_string_lossy().into_owned());
        if let Some(port_file) = &self.port_file {
            paths.push(port_file.to_string_lossy().into_owned());
        }
        match &self.install_key_backup {
            Some(persistence_kit::InstallKeyBackup::Directory(folder)) => {
                paths.push(folder.to_string_lossy().into_owned());
            }
            #[cfg(windows)]
            Some(persistence_kit::InstallKeyBackup::Registry { .. }) => {}
            None => {}
        }
        let home = ["HOME", "USERPROFILE"]
            .iter()
            .filter_map(|key| std::env::var(key).ok())
            .find(|value| !value.is_empty());
        if let Some(home) = home {
            paths.push(home);
        }
        let resolved: Vec<String> = paths
            .iter()
            .filter(|p| !p.is_empty())
            .filter_map(|p| std::fs::canonicalize(p).ok())
            .map(|c| c.to_string_lossy().into_owned())
            .filter(|c| !paths.contains(c))
            .collect();
        paths.extend(resolved);
        paths
    }
}
