use std::fmt;

use super::HarnessError;

impl fmt::Display for HarnessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HarnessError::Io { path, message } => write!(f, "cannot read {path}: {message}"),
            HarnessError::InvalidCaseFile { file, reason } => write!(f, "invalid case file {file}: {reason}"),
            HarnessError::NoCases => write!(f, "the folder holds no case"),
        }
    }
}

impl std::error::Error for HarnessError {}
