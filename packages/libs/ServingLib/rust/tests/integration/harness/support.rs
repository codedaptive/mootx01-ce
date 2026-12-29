use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;
use serving_lib::{ConformanceVectorFolder, FramePort, FrameReply, HarnessError};

#[derive(Default)]
pub struct MethodPort {
    posts: AtomicUsize,
}

impl MethodPort {
    pub fn posts(&self) -> usize {
        self.posts.load(Ordering::SeqCst)
    }
}

impl FramePort for MethodPort {
    fn post_frame(&self, frame: &[u8]) -> Result<FrameReply, String> {
        self.posts.fetch_add(1, Ordering::SeqCst);
        let request: Value = serde_json::from_slice(frame).map_err(|error| error.to_string())?;
        let (status, body): (u16, &[u8]) = match request["method"].as_str() {
            Some("ok") => (200, br#"{"jsonrpc":"2.0","id":1,"result":{"value":7}}"#),
            Some("teapot") => (418, br#"{"jsonrpc":"2.0","id":1,"result":{"value":7}}"#),
            Some("text") => (200, b"plain text"),
            _ => return Err("connection refused".to_string()),
        };
        Ok(FrameReply { status: Some(status), body: body.to_vec() })
    }
}

pub struct DirFolder(pub PathBuf);

fn io_error(path: &Path, error: std::io::Error) -> HarnessError {
    HarnessError::Io { path: path.display().to_string(), message: error.to_string() }
}

impl ConformanceVectorFolder for DirFolder {
    fn vector_files(&self) -> Result<BTreeMap<String, Vec<u8>>, HarnessError> {
        let mut files = BTreeMap::new();
        for entry in fs::read_dir(&self.0).map_err(|error| io_error(&self.0, error))? {
            let path = entry.map_err(|error| io_error(&self.0, error))?.path();
            if path.is_file() {
                let name = path.file_name().map_or(String::new(), |name| name.to_string_lossy().into_owned());
                files.insert(name, fs::read(&path).map_err(|error| io_error(&path, error))?);
            }
        }
        Ok(files)
    }
}

pub fn case_folder(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("serving-lib-harness-{name}-{}", std::process::id()));
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    fs::create_dir_all(&folder).unwrap();
    for (file, text) in files {
        fs::write(folder.join(file), text).unwrap();
    }
    folder
}
