use std::path::PathBuf;

use crate::ComputeUnit;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnnxRuntimeError {
    NoLibraryPath,
    LibraryNotFound(PathBuf),
    LibraryPathNotUtf8(PathBuf),
    AlreadyLoadedFrom { loaded: PathBuf, requested: PathBuf },
    LoadFailed(PathBuf),
    NoProviderDevice { provider: String, unit: ComputeUnit },
    NulInName(String),
    NulInPath(PathBuf),
    OrtStatus { message: String },
    NoEpDeviceAtIndex(usize),
    RuntimeNotLoaded,
    UnknownHardwareDeviceType(i32),
    CacheDirNotUtf8(PathBuf),
    CacheDirNotCreated { path: PathBuf, message: String },
    CacheDirRequired { unit: ComputeUnit },
    CacheDirNotListed { path: PathBuf, message: String },
    CacheDirNotRemoved { entries: Vec<(PathBuf, String)> },
    PlanFolderNotRead { path: PathBuf, message: String },
}
