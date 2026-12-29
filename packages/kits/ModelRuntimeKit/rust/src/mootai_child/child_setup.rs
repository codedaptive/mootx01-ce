use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use super::{is_executable_file, MootAIChildLimits, MootAIDeathReport, MootAIFailure, MootAIUptime};

pub(super) struct ChildSetup {
    pub(super) executable: PathBuf,
    pub(super) arguments_prefix: Vec<OsString>,
    pub(super) limits: MootAIChildLimits,
    pub(super) uptime: MootAIUptime,
    pub(super) on_child_death: Option<MootAIDeathReport>,
    pub(super) next_request_id: AtomicU64,
}

impl ChildSetup {
    pub(super) fn new(executable: PathBuf, arguments_prefix: Vec<OsString>, limits: MootAIChildLimits, uptime: MootAIUptime,
                      on_child_death: Option<MootAIDeathReport>) -> Result<Self, MootAIFailure> {
        if !is_executable_file(&executable) || arguments_prefix.is_empty() {
            return Err(MootAIFailure::Unavailable("mootai executable is unavailable".into()));
        }
        Ok(Self { executable, arguments_prefix, limits, uptime, on_child_death, next_request_id: AtomicU64::new(1) })
    }
}
