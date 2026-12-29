// codechi:test rit
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::PathBuf;

use aria_mcp::dispatcher::Dispatcher;
use aria_mcp::http_server::test_seams::route;
use aria_mcp::server::ServerConfig;
use loopback_http::HTTPRequest;
use serving_lib::{ConformanceHarness, ConformanceVectorFolder, FramePort, FrameReply, HarnessError};

struct InProcessRoutePort(Dispatcher);

impl FramePort for InProcessRoutePort {
    fn post_frame(&self, frame: &[u8]) -> Result<FrameReply, String> {
        let headers = HashMap::from([
            ("host".to_string(), "127.0.0.1:8765".to_string()),
            ("content-type".to_string(), "application/json".to_string()),
        ]);
        let length = i64::try_from(frame.len()).map_err(|error| error.to_string())?;
        let request =
            HTTPRequest::new("POST".to_string(), "/mcp".to_string(), String::new(), headers, frame.to_vec(), length);
        let (status, body) = route(&request, &self.0, None);
        Ok(FrameReply { status: Some(status), body })
    }
}

struct ServingConformanceFolder(PathBuf);

impl ConformanceVectorFolder for ServingConformanceFolder {
    fn vector_files(&self) -> Result<BTreeMap<String, Vec<u8>>, HarnessError> {
        let io = |error: std::io::Error| HarnessError::Io { path: self.0.display().to_string(), message: error.to_string() };
        let mut files = BTreeMap::new();
        for entry in fs::read_dir(&self.0).map_err(io)? {
            let path = entry.map_err(io)?.path();
            if path.extension().is_some_and(|extension| extension == "json") {
                let name = path.file_name().map_or(String::new(), |name| name.to_string_lossy().into_owned());
                files.insert(name, fs::read(&path).map_err(io)?);
            }
        }
        Ok(files)
    }
}

#[test]
fn every_case_of_the_folder_matches_the_server() {
    let config = ServerConfig::default_inmemory();
    let dispatcher =
        Dispatcher::new(config.registry, &config.server_name, &config.server_version, &config.build_serial, None);
    let folder = ServingConformanceFolder(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../Tests/ServingConformance"));
    let report = ConformanceHarness::run_folder(&InProcessRoutePort(dispatcher), &folder).expect("the folder runs");
    assert_eq!(report.differing, vec![]);
    assert_eq!(report.cases_run, 16);
}
