use std::collections::VecDeque;
use std::io::{self, Read};
use std::sync::Mutex;

use serving_lib::{FramePort, FrameReply, FrameSink, Logger};

pub const NOTIFICATION: &[u8] = br#"{"jsonrpc":"2.0","method":"notifications/cancelled"}"#;

pub fn reply(status: Option<u16>, body: &[u8]) -> Result<FrameReply, String> {
    Ok(FrameReply { status, body: body.to_vec() })
}

pub struct FnPort<F>(pub F);

impl<F: Fn(&[u8]) -> Result<FrameReply, String> + Send + Sync> FramePort for FnPort<F> {
    fn post_frame(&self, frame: &[u8]) -> Result<FrameReply, String> {
        (self.0)(frame)
    }
}

#[derive(Default)]
pub struct RecordingSink(Mutex<Vec<Vec<u8>>>);

impl RecordingSink {
    pub fn frames(&self) -> Vec<Vec<u8>> {
        self.0.lock().unwrap().clone()
    }
}

impl FrameSink for RecordingSink {
    fn write_frame(&self, frame: &[u8]) {
        self.0.lock().unwrap().push(frame.to_vec());
    }
}

#[derive(Default)]
pub struct RecordingLogger(pub Mutex<Vec<String>>);

impl Logger for RecordingLogger {
    fn log(&self, line: &str) {
        self.0.lock().unwrap().push(line.to_string());
    }
}

pub struct ScriptedReader(pub VecDeque<io::Result<Vec<u8>>>);

impl Read for ScriptedReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let Some(step) = self.0.pop_front() else { return Ok(0) };
        let chunk = step?;
        buf[..chunk.len()].copy_from_slice(&chunk);
        Ok(chunk.len())
    }
}
