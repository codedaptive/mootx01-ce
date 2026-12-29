use std::path::Path;

use super::ManagerConfig;

impl ManagerConfig {
    /// The private paths this config names, for the binary's fatal-line redaction
    /// (`crate::fatal_line`): the store path and its parent directory. A store error can
    /// name either (the file, or the folder it could not create), and both sit under the
    /// user's configuration directory. Collect them before the config moves into a
    /// `MootManager`.
    pub fn private_paths(&self) -> Vec<String> {
        let mut paths = vec![self.store_path.clone()];
        if let Some(parent) = Path::new(&self.store_path).parent() {
            let parent = parent.to_string_lossy();
            if !parent.is_empty() {
                paths.push(parent.into_owned());
            }
        }
        paths
    }
}
