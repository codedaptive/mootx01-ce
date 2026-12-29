// codechi:test rit
use super::{run_manager_lane_setup, SetupFiles, SetupTerminal, SetupTransport};
use std::io;

const CHALLENGE: &str = "distinctive-secret-challenge";
const CODE: &str = "ABCD234567";

#[derive(Default)]
struct Terminal { available: bool, output: Vec<u8>, calls: usize }
impl SetupTerminal for Terminal {
    fn open(&mut self) -> io::Result<()> {
        self.calls += 1;
        if self.available { Ok(()) } else { Err(io::Error::new(io::ErrorKind::NotConnected, "no terminal")) }
    }
    fn write(&mut self, text: &str) -> io::Result<()> { self.output.extend_from_slice(text.as_bytes()); Ok(()) }
}
struct Files { port: Option<Vec<u8>>, challenge: Vec<u8>, reads: Vec<(String, usize)> }
impl Default for Files {
    fn default() -> Self { Self { port: Some(b"4242\n".to_vec()), challenge: CHALLENGE.as_bytes().to_vec(), reads: vec![] } }
}
impl SetupFiles for Files {
    fn read_port(&mut self, limit: usize) -> io::Result<Option<Vec<u8>>> {
        self.reads.push(("port".into(), limit)); Ok(self.port.clone())
    }
    fn read_challenge(&mut self, limit: usize) -> io::Result<Vec<u8>> {
        self.reads.push(("challenge".into(), limit)); Ok(self.challenge.clone())
    }
}
#[derive(Default)]
struct Transport { calls: Vec<(u16, String, Vec<u8>)>, fail_open: bool }
impl SetupTransport for Transport {
    fn post(&mut self, port: u16, path: &str, body: &[u8]) -> io::Result<(u16, Vec<u8>)> {
        self.calls.push((port, path.into(), body.to_vec()));
        if path == "/manager/setup-window/challenge" { return Ok((204, vec![])); }
        if self.fail_open { return Err(io::Error::other(format!("{CHALLENGE} {CODE}"))); }
        Ok((200, format!(r#"{{"code":"{CODE}"}}"#).into_bytes()))
    }
}
fn terminal() -> Terminal { Terminal { available: true, ..Terminal::default() } }

#[test]
fn no_terminal_refuses_before_file_reads_or_transport_and_stdout_is_empty() {
    let mut terminal = Terminal::default();
    let mut files = Files::default();
    let mut transport = Transport::default();
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    assert!(run_manager_lane_setup(&mut terminal, &mut files, &mut transport, &mut stdout, &mut stderr).is_err());
    assert_eq!(terminal.calls, 1);
    assert!(terminal.output.is_empty());
    assert!(files.reads.is_empty());
    assert!(transport.calls.is_empty());
    assert!(stdout.is_empty());
    assert!(!stderr.is_empty());
    let first = stderr.clone();
    let mut stderr2 = Vec::new();
    assert!(run_manager_lane_setup(&mut Terminal::default(), &mut Files::default(), &mut Transport::default(), &mut Vec::new(), &mut stderr2).is_err());
    assert_eq!(first, stderr2);
}

#[test]
fn absent_port_reports_lane_not_running_without_transport() {
    let mut files = Files { port: None, ..Files::default() };
    let mut transport = Transport::default();
    let mut stderr = Vec::new();
    assert!(run_manager_lane_setup(&mut terminal(), &mut files, &mut transport, &mut Vec::new(), &mut stderr).is_err());
    assert!(String::from_utf8(stderr).unwrap().contains("manager lane is not running"));
    assert!(transport.calls.is_empty());
}

#[test]
fn port_file_read_is_capped_at_sixteen_bytes() {
    let mut files = Files { port: Some(b"12345678901234567".to_vec()), ..Files::default() };
    let mut transport = Transport::default();
    assert!(run_manager_lane_setup(&mut terminal(), &mut files, &mut transport, &mut Vec::new(), &mut Vec::new()).is_err());
    assert_eq!(files.reads, vec![("port".into(), 16)]);
    assert!(transport.calls.is_empty());
}

#[test]
fn success_writes_code_and_one_instruction_only_to_terminal() {
    let mut terminal = terminal();
    let mut files = Files::default();
    let mut transport = Transport::default();
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    run_manager_lane_setup(&mut terminal, &mut files, &mut transport, &mut stdout, &mut stderr).unwrap();
    assert!(stdout.is_empty());
    assert!(stderr.is_empty());
    let output = String::from_utf8(terminal.output).unwrap();
    let lines: Vec<_> = output.lines().collect();
    assert_eq!(lines, ["Manager lane setup code: ABCD234567", "Enter this code in moot-mgr within 5 minutes to set the manager password."]);
    assert!(!output.contains(CHALLENGE));
    assert_eq!(transport.calls.len(), 2);
    assert_eq!((transport.calls[0].0, transport.calls[0].1.as_str(), transport.calls[0].2.as_slice()), (4242, "/manager/setup-window/challenge", b"".as_slice()));
    assert_eq!((transport.calls[1].0, transport.calls[1].1.as_str()), (4242, "/manager/setup-window/open"));
    assert_eq!(serde_json::from_slice::<serde_json::Value>(&transport.calls[1].2).unwrap(), serde_json::json!({"challenge":CHALLENGE}));
    assert_eq!(files.reads[0], ("port".into(), 16));
    assert_eq!(files.reads[1], ("challenge".into(), 64));
}

#[test]
fn transport_errors_and_debug_redact_challenge_and_code() {
    let mut terminal = terminal();
    let mut files = Files::default();
    let mut transport = Transport { fail_open: true, ..Transport::default() };
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let error = run_manager_lane_setup(&mut terminal, &mut files, &mut transport, &mut stdout, &mut stderr).unwrap_err();
    for text in [format!("{error}"), format!("{error:?}"), String::from_utf8(stderr).unwrap()] {
        assert!(!text.contains(CHALLENGE));
        assert!(!text.contains(CODE));
    }
    assert!(stdout.is_empty());
    assert!(terminal.output.is_empty());
}
