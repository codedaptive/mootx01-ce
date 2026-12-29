use std::collections::BTreeMap;
use std::sync::Mutex;

use serving_lib::{ConformanceHarness, ConformanceReport, ConformanceVectorFolder, FramePort, FrameReply, HarnessError};

const PARSE_ERROR: &[u8] = br#"{"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}"#;

struct MemoryFolder(BTreeMap<String, Vec<u8>>);

impl ConformanceVectorFolder for MemoryFolder {
    fn vector_files(&self) -> Result<BTreeMap<String, Vec<u8>>, HarnessError> {
        Ok(self.0.clone())
    }
}

struct RecordingPort {
    status: u16,
    frames: Mutex<Vec<Vec<u8>>>,
}

impl FramePort for RecordingPort {
    fn post_frame(&self, frame: &[u8]) -> Result<FrameReply, String> {
        self.frames.lock().map_err(|error| error.to_string())?.push(frame.to_vec());
        Ok(FrameReply { status: Some(self.status), body: PARSE_ERROR.to_vec() })
    }
}

pub(super) fn run(status: u16, cases: &str) -> (Result<ConformanceReport, HarnessError>, Vec<Vec<u8>>) {
    let port = RecordingPort { status, frames: Mutex::new(Vec::new()) };
    let file = format!(r#"{{"format":"serving-conformance-v1","cases":[{cases}]}}"#);
    let folder = MemoryFolder(BTreeMap::from([("cases.json".to_string(), file.into_bytes())]));
    let result = ConformanceHarness::run_folder(&port, &folder);
    (result, port.frames.into_inner().unwrap())
}

pub(super) fn report_rows(rows: &[(&str, &dyn Fn())]) {
    let mut failed = Vec::new();
    for (name, row) in rows {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(row)).is_err() {
            failed.push(*name);
            eprintln!("FAIL: {name}");
        } else {
            eprintln!("PASS: {name}");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
