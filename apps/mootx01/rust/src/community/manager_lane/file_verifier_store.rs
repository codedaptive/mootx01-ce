//! `FileVerifierStore`: the manager lane verifier kept as an owner-only JSON
//! file. The file holds the verifier only, never the password.

use super::manager_lane_file_error::ManagerLaneFileError;
use super::manager_lane_verifier::ManagerLaneVerifier;
use super::manager_lane_verifier_store::ManagerLaneVerifierStore;
use super::write_owner_only_atomically::write_owner_only_atomically;
use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::PathBuf;

/// The largest file `load` accepts: 4096 bytes. A verifier encodes to well
/// under that, so a larger file is damage, and it is never read whole.
const MAXIMUM_FILE_BYTES: u64 = 4096;

/// The verifier as JSON at one path, written by `write_owner_only_atomically`.
#[derive(Debug, Clone)]
pub struct FileVerifierStore {
    path: PathBuf,
}

impl FileVerifierStore {
    /// The verifier file's name. manager_lane_run.rs keeps it in the layout
    /// folder it is given, the community-daemon folder for `mootx01 serve`.
    pub const FILE_NAME: &'static str = "manager-lane-verifier.json";

    /// The store at `path`, the file itself (manager_lane_run.rs gives it
    /// `FILE_NAME` in its layout folder).
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl ManagerLaneVerifierStore for FileVerifierStore {
    /// `None` when the file is absent. Reads at most 4097 bytes: more than
    /// 4096 is `read`/EFBIG, and bytes that do not decode as a verifier (an
    /// earlier format or damage) are `decode`/0.
    fn load(&self) -> Result<Option<ManagerLaneVerifier>, ManagerLaneFileError> {
        let file = match File::open(&self.path) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(ManagerLaneFileError::io("open", &error)),
        };
        let mut bytes = Vec::new();
        file.take(MAXIMUM_FILE_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| ManagerLaneFileError::io("read", &error))?;
        if bytes.len() as u64 > MAXIMUM_FILE_BYTES {
            return Err(ManagerLaneFileError { call: "read", code: libc::EFBIG });
        }
        serde_json::from_slice(&bytes).map(Some).map_err(|_| ManagerLaneFileError { call: "decode", code: 0 })
    }

    fn save(&self, verifier: ManagerLaneVerifier) -> Result<(), ManagerLaneFileError> {
        let bytes = serde_json::to_vec(&verifier).map_err(|_| ManagerLaneFileError { call: "encode", code: 0 })?;
        write_owner_only_atomically(&self.path, &bytes)
    }
}
