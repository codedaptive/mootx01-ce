use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub enum SyncEvent {
    Start(PathBuf),
    Stop,
}
