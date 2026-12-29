#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallKeyRestore {
    Restored,
    AlreadyPresent,
    NotNeeded,
}
