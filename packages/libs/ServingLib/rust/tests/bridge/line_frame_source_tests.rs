// codechi:test zit
use std::collections::VecDeque;
use std::io::{self, ErrorKind};

use serving_lib::{FrameRead, FrameSource, LineFrameSource, MAX_FRAME_BYTES, MAX_IN_FLIGHT_FRAMES};

use super::bridge_fakes::ScriptedReader;

const CAP: usize = 4_194_304;

fn frame(bytes: &[u8]) -> FrameRead {
    FrameRead::Frame(bytes.to_vec())
}

fn drain(source: &mut dyn FrameSource) -> Result<Vec<FrameRead>, ErrorKind> {
    let mut reads = Vec::new();
    loop {
        match source.next_frame() {
            Ok(FrameRead::End) => return Ok(reads),
            Ok(read) => reads.push(read),
            Err(error) => return Err(error.kind()),
        }
    }
}

fn joined(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

#[test]
fn frame_size_cap_matches_rust_constant() {
    assert_eq!(MAX_FRAME_BYTES, CAP);
    assert_eq!(MAX_IN_FLIGHT_FRAMES, 16);
}

#[test]
fn line_frame_source_splits_and_caps_frames() {
    let at_cap = vec![b'a'; CAP];
    let over_cap = vec![b'b'; CAP + 1];
    let far_over_cap = vec![b'c'; 3 * CAP];
    let rows: Vec<(&str, Vec<u8>, Vec<FrameRead>)> = vec![
        ("two frames", b"a\nb\n".to_vec(), vec![frame(b"a"), frame(b"b")]),
        ("empty lines come through as empty frames", b"\n\nx\n".to_vec(), vec![frame(b""), frame(b""), frame(b"x")]),
        ("trailing carriage returns are stripped", b"a\r\r\n".to_vec(), vec![frame(b"a")]),
        ("CR-only line is an empty frame", b"\r\n".to_vec(), vec![frame(b"")]),
        ("inner carriage return is kept", b"a\rb\r\n".to_vec(), vec![frame(b"a\rb")]),
        ("whitespace line is a frame", b"  \n".to_vec(), vec![frame(b"  ")]),
        ("invalid UTF-8 line is a frame byte for byte", b"\xff\xfe\n".to_vec(), vec![frame(&[0xff, 0xfe])]),
        ("empty input ends with no frame", Vec::new(), vec![]),
        ("unterminated tail at end of input is a frame", b"a\nunterminated".to_vec(), vec![frame(b"a"), frame(b"unterminated")]),
        ("tail of exactly the cap passes", at_cap.clone(), vec![FrameRead::Frame(at_cap.clone())]),
        ("cap-sized tail plus carriage return is oversized", joined(&[&at_cap, b"\r"]), vec![FrameRead::Oversized]),
        ("tail of discarded oversized line is not reported twice", joined(&[&over_cap, b"tail"]), vec![FrameRead::Oversized]),
        ("CR-only tail is an empty frame", b"\r".to_vec(), vec![frame(b"")]),
        ("trailing carriage returns are stripped from tail", b"a\r\r".to_vec(), vec![frame(b"a")]),
        ("frame of exactly the cap passes", joined(&[&at_cap, b"\nz\n"]), vec![FrameRead::Frame(at_cap.clone()), frame(b"z")]),
        ("frame one byte over the cap is dropped whole", joined(&[&over_cap, b"\nz\n"]), vec![FrameRead::Oversized, frame(b"z")]),
        ("cap-sized frame plus carriage return is dropped whole", joined(&[&at_cap, b"\r\nz\n"]), vec![FrameRead::Oversized, frame(b"z")]),
        ("long newline-less run is dropped once", joined(&[&far_over_cap, b"\nz\n"]), vec![FrameRead::Oversized, frame(b"z")]),
        ("oversized run at end of input", over_cap.clone(), vec![FrameRead::Oversized]),
    ];
    let mut errors = Vec::new();
    for (name, input, expected) in rows {
        let actual = drain(&mut LineFrameSource::new(input.as_slice()));
        if actual != Ok(expected) {
            errors.push(format!("{name}: actual {actual:?}"));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
fn line_frame_source_read_errors() {
    let mut oversized_steps = Vec::new();
    let mut pending = 0;
    for mut remaining in [3_000_000, 2_000_000] {
        while remaining > 0 {
            let size = remaining.min(65_536).min(CAP + 1 - pending);
            oversized_steps.push(Ok(vec![b'a'; size]));
            remaining -= size;
            pending += size;
            if pending == CAP + 1 {
                pending = 0;
            }
        }
    }
    let mut oversized_tail_steps: Vec<io::Result<Vec<u8>>> = oversized_steps
        .iter()
        .map(|step| Ok(step.as_ref().unwrap().clone()))
        .collect();
    oversized_tail_steps.push(Ok(b"tail".to_vec()));
    oversized_steps.push(Ok(b"tail\nz\n".to_vec()));
    let rows: Vec<(&str, Vec<io::Result<Vec<u8>>>, Result<Vec<FrameRead>, ErrorKind>)> = vec![
        (
            "oversized across reads",
            oversized_steps,
            Ok(vec![FrameRead::Oversized, frame(b"z")]),
        ),
        (
            "oversized across reads ending with no newline",
            oversized_tail_steps,
            Ok(vec![FrameRead::Oversized]),
        ),
        (
            "interrupted read is retried",
            vec![Err(ErrorKind::Interrupted.into()), Ok(b"a\n".to_vec())],
            Ok(vec![frame(b"a")]),
        ),
        (
            "frame split across reads",
            vec![Ok(b"{\"id\"".to_vec()), Ok(b":1}\n".to_vec())],
            Ok(vec![frame(b"{\"id\":1}")]),
        ),
        (
            "read error after a frame",
            vec![Ok(b"a\n".to_vec()), Err(ErrorKind::BrokenPipe.into())],
            Err(ErrorKind::BrokenPipe),
        ),
    ];
    for (name, steps, expected) in rows {
        let actual = drain(&mut LineFrameSource::new(ScriptedReader(VecDeque::from(steps))));
        assert_eq!(actual, expected, "{name}");
    }
}
