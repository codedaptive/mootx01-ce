//! `EnvironmentRestore`: captures `MOOTX01_VAULT` and `MOOTX01_MEMORY_TOOL` and
//! puts them back on drop.

use std::ffi::OsString;

pub(super) struct EnvironmentRestore {
    vault: Option<OsString>,
    memory: Option<OsString>,
}

impl EnvironmentRestore {
    pub(super) fn capture() -> Self {
        Self {
            vault: std::env::var_os("MOOTX01_VAULT"),
            memory: std::env::var_os("MOOTX01_MEMORY_TOOL"),
        }
    }
}

impl Drop for EnvironmentRestore {
    fn drop(&mut self) {
        match &self.vault {
            Some(value) => std::env::set_var("MOOTX01_VAULT", value),
            None => std::env::remove_var("MOOTX01_VAULT"),
        }
        match &self.memory {
            Some(value) => std::env::set_var("MOOTX01_MEMORY_TOOL", value),
            None => std::env::remove_var("MOOTX01_MEMORY_TOOL"),
        }
    }
}
