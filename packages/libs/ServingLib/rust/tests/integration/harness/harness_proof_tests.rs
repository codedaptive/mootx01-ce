use super::stand_in_server;
use super::support::DirFolder;
use serving_lib::{ConformanceHarness, FramePort, FrameReply};
use std::io::Write;
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::time::Duration;

struct LoopbackPort(SocketAddr);

impl FramePort for LoopbackPort {
    fn post_frame(&self, frame: &[u8]) -> Result<FrameReply, String> {
        let mut stream = TcpStream::connect_timeout(&self.0, Duration::from_secs(10))
            .map_err(|e| e.to_string())?;
        stream.set_write_timeout(Some(Duration::from_secs(10))).map_err(|e| e.to_string())?;
        write!(stream, "POST / HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", self.0, frame.len())
            .map_err(|e| e.to_string())?;
        stream.write_all(frame).map_err(|e| e.to_string())?;
        let (header, body) = stand_in_server::read_message(&mut stream)?;
        let status = header.lines().next().and_then(|line| line.split_whitespace().nth(1))
            .ok_or("missing HTTP status")?.parse::<u16>().map_err(|e| e.to_string())?;
        Ok(FrameReply { status: Some(status), body })
    }
}

#[test]
fn run_folder_reports_only_the_wrong_case_from_a_loopback_server() {
    let (address, server) = stand_in_server::start();
    let folder = DirFolder(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/integration/harness/fixtures"));
    let report = ConformanceHarness::run_folder(&LoopbackPort(address), &folder).unwrap();
    server.join().unwrap();

    assert_eq!(report.cases_run, 4);
    assert_eq!(report.differing.len(), 1);
    assert_eq!(report.differing[0].file, "serving_conformance_proof.json");
    assert_eq!(report.differing[0].case, "wrong_field");
}
