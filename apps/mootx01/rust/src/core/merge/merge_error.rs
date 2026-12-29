//! Why a config merge failed.

use std::path::PathBuf;

mod display;
mod from_io_error;
mod from_json_error;

#[derive(Debug)]
pub enum MergeError {
    /// Existing file content is the wrong format; refusing to overwrite.
    MalformedConfig { path: PathBuf, detail: String },
    Io(std::io::Error),
    Json(serde_json::Error),
}
