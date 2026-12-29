use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProviderInstall {
    Ready(PathBuf),
    NotReady,
    Absent,
    Failed(i32),
}
