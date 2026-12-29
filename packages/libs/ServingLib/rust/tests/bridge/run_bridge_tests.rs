// codechi:test zit
use std::io::{self, Read};
use std::sync::{Arc, Mutex};

use serving_lib::{run_bridge as bridge, LineFrameSource};

use super::bridge_fakes::{reply, FnPort, RecordingLogger, RecordingSink};
use super::support::probe_profile;

#[test]
fn run_bridge() {
    let drop_line = "probe proxy: frame exceeds 4194304 byte limit, dropped";
    let oversized = vec![b'a'; 4_194_305];
    let rows: [(&str, Vec<Vec<u8>>, Vec<&[u8]>, Vec<&str>); 16] = [
        ("oversized frame dropped", vec![[oversized.as_slice(), b"\n{\"id\":2}\n"].concat()], vec![b"{\"id\":2}"], vec![drop_line]),
        ("oversized line and remainder through newline dropped", vec![oversized.clone(), b"{\"id\":3}\n".to_vec()], vec![], vec![drop_line]),
        ("last line without newline forwarded", vec![b"{\"id\":1}".to_vec()], vec![b"{\"id\":1}"], vec![]),
        ("CR-only tail skipped", vec![b"\r".to_vec()], vec![], vec![]),
        ("tail with trailing CRs forwarded stripped", vec![b"{\"id\":1}\r\r".to_vec()], vec![b"{\"id\":1}"], vec![]),
        ("oversized tail dropped and logged once", vec![oversized.clone()], vec![], vec![drop_line]),
        ("tail of discarded oversized line logged once", vec![oversized.clone(), b"tail".to_vec()], vec![], vec![drop_line]),
        ("oversized across reads ending with no newline logged once", vec![vec![b'a'; 3_000_000], vec![b'a'; 2_000_000], b"tail".to_vec()], vec![], vec![drop_line]),
        (
            "oversized across reads",
            vec![vec![b'a'; 3_000_000], vec![b'a'; 2_000_000], b"tail\n{\"id\":3}\n".to_vec()],
            vec![b"{\"id\":3}"],
            vec![drop_line],
        ),
        ("CR-only line skipped", vec![b"\r\n\r\r\n{\"id\":1}\n".to_vec()], vec![b"{\"id\":1}"], vec![]),
        ("discarded oversized line CR tail at EOF", vec![oversized.clone(), b"\r\r".to_vec()], vec![], vec![drop_line]),
        ("frame after discarded oversized line CR tail posted", vec![oversized.clone(), b"\r\r\n{\"id\":4}".to_vec()], vec![b"{\"id\":4}"], vec![drop_line]),
        ("last CR-only line skipped", vec![b"{\"id\":1}\n\r".to_vec()], vec![b"{\"id\":1}"], vec![]),
        ("whitespace-only lines forwarded CR stripped", vec![b"  \t\n \t \r\n".to_vec()], vec![b"  \t", b" \t "], vec![]),
        ("whitespace-only tail forwarded CR stripped", vec![b" \t\r".to_vec()], vec![b" \t"], vec![]),
        ("CRLF frame forwards without CR", vec![b"{\"id\":1}\r\n{\"a\":\"x\ry\"}\r\r\n".to_vec()], vec![b"{\"id\":1}", b"{\"a\":\"x\ry\"}"], vec![]),
    ];
    let mut errors = Vec::new();
    for (name, chunks, mut expected, expected_log) in rows {
        let empty: Box<dyn Read + '_> = Box::new(io::empty());
        let reader = chunks.iter().fold(empty, |reader, chunk| Box::new(reader.chain(chunk.as_slice())));
        let posted = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&posted);
        let port = Arc::new(FnPort(move |frame: &[u8]| {
            recorded.lock().unwrap().push(frame.to_vec());
            reply(Some(200), frame)
        }));
        let sink = Arc::new(RecordingSink::default());
        let logger = RecordingLogger::default();

        bridge(&mut LineFrameSource::new(reader), port, sink.clone(), &logger, &probe_profile());

        expected.sort();
        let mut posted = posted.lock().unwrap().clone();
        posted.sort();
        if posted != expected {
            errors.push(format!("{name}: posted {posted:?}"));
        }
        let mut written = sink.frames();
        written.sort();
        if written != expected {
            errors.push(format!("{name}: written {written:?}"));
        }
        if logger.lines() != expected_log {
            errors.push(format!("{name}: log lines {:?}", logger.lines()));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}
