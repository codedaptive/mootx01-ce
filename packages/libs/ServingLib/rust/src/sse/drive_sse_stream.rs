use super::{HeartbeatTimer, SseSink};

pub fn drive_sse_stream(sink: &mut dyn SseSink, timer: &mut dyn HeartbeatTimer) {
    if !sink.write_head() {
        return;
    }
    while timer.wait_tick() && sink.send_comment("heartbeat") {}
}
