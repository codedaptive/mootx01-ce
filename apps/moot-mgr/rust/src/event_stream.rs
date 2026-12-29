// event_stream.rs — stream_events: the SSE live tail of GET /api/events (`?stream=1` or
// `Accept: text/event-stream`).
//
// Twin of Swift HTTPReadAPI.streamEvents and its stream cap in HTTPReadAPI.serve. The
// store has no change hook, so the tail is a bounded poll: every second it reads the newest
// events and sends those newer than the last one sent. The deadline bounds a forgotten
// client; browsers reconnect on their own (EventSource).

use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::api_payloads::encode_sorted;
use crate::manager::MootManager;
use crate::sse_stream::SseStream;

/// Most streams open at once. Each holds a connection slot for its whole life, so the cap
/// keeps slots free for control verbs and ordinary reads.
const MAX_STREAMS: usize = 8;
/// Events read per poll, newest first.
const POLL_LIMIT: usize = 200;
const POLL_INTERVAL: Duration = Duration::from_secs(1);
const STREAM_LIFETIME: Duration = Duration::from_secs(3600);

/// Run one live-tail stream on `out` when a stream slot is free, counting open streams in
/// `open_streams`. False when all `MAX_STREAMS` slots are taken: nothing was written, and
/// the caller answers 503. True once the stream has ended, however it ended; its slot is
/// released by then. The manager lock is held only for each store read, never while
/// sleeping or writing.
pub(crate) fn stream_events(
    out: &mut impl Write,
    open_streams: &AtomicUsize,
    manager: &Mutex<MootManager>,
    running: &AtomicBool,
) -> bool {
    let admitted = open_streams
        .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |n| (n < MAX_STREAMS).then_some(n + 1))
        .is_ok();
    if !admitted {
        return false;
    }
    let _slot = SlotRelease(open_streams);
    tail(out, manager, running);
    true
}

/// Releases a stream slot on drop, so every exit (a panic included) frees it.
struct SlotRelease<'a>(&'a AtomicUsize);

impl Drop for SlotRelease<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Write the head, then poll and send until the deadline passes, the host stops, a store
/// read fails or a write fails.
fn tail(out: &mut impl Write, manager: &Mutex<MootManager>, running: &AtomicBool) {
    let mut sse = SseStream::new(out);
    if !sse.write_head() {
        return;
    }
    // Epoch milliseconds of the newest event sent; events at or before the epoch never go.
    let mut last_sent: i64 = 0;
    let deadline = Instant::now() + STREAM_LIFETIME;
    while Instant::now() < deadline && running.load(Ordering::SeqCst) {
        let read = manager.lock().map_err(drop).and_then(|m| m.events_payload(POLL_LIMIT).map_err(drop));
        let Ok(snapshot) = read else { return };
        // The payload is newest first; send oldest first, each newer than the last event
        // sent before this poll.
        let floor = last_sent;
        for event in snapshot.events.iter().rev() {
            let Some(ts) = persistence_kit::timestamp::parse_iso8601(&event.ts).filter(|t| *t > floor) else {
                continue;
            };
            last_sent = last_sent.max(ts);
            let Ok(json) = encode_sorted(event) else { continue };
            if !sse.send(&String::from_utf8_lossy(&json)) {
                return;
            }
        }
        std::thread::sleep(POLL_INTERVAL);
    }
}
