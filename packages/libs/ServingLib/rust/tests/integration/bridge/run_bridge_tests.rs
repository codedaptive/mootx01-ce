use std::collections::VecDeque;
use std::io::ErrorKind;
use std::sync::{Arc, Mutex};

use serving_lib::{run_bridge, BridgeEnd, FramePort, LineFrameSource};

use super::bridge_fakes::{reply, FnPort, RecordingLogger, RecordingSink, ScriptedReader, NOTIFICATION};
use super::profile::mootx01_profile;

const RELAYED: &[u8] = br#"{"jsonrpc":"2.0","id":1,"method":"relay"}"#;
const EMPTY_500: &[u8] = br#"{"jsonrpc":"2.0","id":2,"method":"empty"}"#;
const REFUSED: &[u8] = br#"{"jsonrpc":"2.0","id":"three","method":"refused"}"#;

fn daemon(posted: Arc<Mutex<Vec<Vec<u8>>>>) -> Arc<dyn FramePort> {
    Arc::new(FnPort(move |frame: &[u8]| {
        posted.lock().unwrap().push(frame.to_vec());
        match frame {
            RELAYED => reply(Some(200), br#"{"jsonrpc":"2.0","id":1,"result":"ok"}"#),
            EMPTY_500 => reply(Some(500), b""),
            REFUSED => Err("refused".to_string()),
            _ => reply(Some(202), b""),
        }
    }))
}

fn sorted(mut frames: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    frames.sort();
    frames
}

#[test]
fn run_bridge_answers_each_request_once_and_waits_at_end_of_input() {
    let input = [RELAYED, b"\n", NOTIFICATION, b"\n\n", EMPTY_500, b"\n", REFUSED, b"\n"].concat();
    let posted = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::new(RecordingSink::default());
    let logger = RecordingLogger::default();

    let end = run_bridge(&mut LineFrameSource::new(input.as_slice()), daemon(Arc::clone(&posted)), sink.clone(), &logger, &mootx01_profile());

    assert_eq!(end, BridgeEnd::EndOfInput);
    let expected_replies: Vec<&[u8]> = vec![
        br#"{"jsonrpc":"2.0","id":"three","error":{"code":-32603,"message":"proxy: refused"}}"#,
        br#"{"jsonrpc":"2.0","id":1,"result":"ok"}"#,
        br#"{"jsonrpc":"2.0","id":2,"error":{"code":-32603,"message":"proxy: empty response (HTTP 500)"}}"#,
    ];
    assert_eq!(sorted(sink.frames()), expected_replies);
    let expected_posts: Vec<&[u8]> = vec![REFUSED, RELAYED, EMPTY_500, NOTIFICATION];
    assert_eq!(sorted(posted.lock().unwrap().clone()), expected_posts);
}

#[test]
fn run_bridge_reports_read_error_after_in_flight_frames_finish() {
    let steps = VecDeque::from(vec![Ok([RELAYED, b"\n"].concat()), Err(std::io::Error::new(ErrorKind::BrokenPipe, "pipe gone"))]);
    let sink = Arc::new(RecordingSink::default());

    let end = run_bridge(
        &mut LineFrameSource::new(ScriptedReader(steps)),
        daemon(Arc::new(Mutex::new(Vec::new()))),
        sink.clone(),
        &RecordingLogger::default(),
        &mootx01_profile(),
    );

    assert_eq!(end, BridgeEnd::ReadError("pipe gone".to_string()));
    let expected: Vec<&[u8]> = vec![br#"{"jsonrpc":"2.0","id":1,"result":"ok"}"#];
    assert_eq!(sink.frames(), expected);
}
