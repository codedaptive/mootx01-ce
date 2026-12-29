use std::sync::Arc;

use serving_lib::{ConcurrencyGate, HeartbeatTimer, SseSink};

pub struct RecordingSink {
    pub head_ok: bool,
    pub comments_ok: usize,
    pub written: Vec<String>,
}

impl RecordingSink {
    pub fn new(head_ok: bool, comments_ok: usize) -> Self {
        Self { head_ok, comments_ok, written: Vec::new() }
    }
}

impl SseSink for RecordingSink {
    fn write_head(&mut self) -> bool {
        self.written.push("head".into());
        self.head_ok
    }

    fn send_comment(&mut self, text: &str) -> bool {
        self.written.push(format!("comment {text}"));
        let sent = self.written.len() - 1;
        sent <= self.comments_ok
    }
}

pub struct CountingTimer {
    pub ticks: usize,
    pub waits: usize,
    pub gate: Option<Arc<ConcurrencyGate>>,
    pub depth_at_wait: Vec<usize>,
}

impl CountingTimer {
    pub fn new(ticks: usize, gate: Option<Arc<ConcurrencyGate>>) -> Self {
        Self { ticks, waits: 0, gate, depth_at_wait: Vec::new() }
    }
}

impl HeartbeatTimer for CountingTimer {
    fn wait_tick(&mut self) -> bool {
        self.waits += 1;
        if let Some(gate) = &self.gate {
            self.depth_at_wait.push(gate.current_depth());
        }
        self.waits <= self.ticks
    }
}

pub fn written(head: bool, comments: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    if head {
        lines.push("head".into());
    }
    lines.extend((0..comments).map(|_| "comment heartbeat".to_string()));
    lines
}
