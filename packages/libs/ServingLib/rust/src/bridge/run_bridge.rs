use std::sync::Arc;
use std::thread::JoinHandle;

use super::{forward_frame, BridgeEnd, FrameGate, FramePort, FrameRead, FrameSink, FrameSource};
use super::{MAX_FRAME_BYTES, MAX_IN_FLIGHT_FRAMES};
use crate::{Logger, ServingProfile};

struct SlotRelease(Arc<FrameGate>);

impl Drop for SlotRelease {
    fn drop(&mut self) {
        self.0.release();
    }
}

pub fn run_bridge(
    source: &mut dyn FrameSource,
    port: Arc<dyn FramePort>,
    sink: Arc<dyn FrameSink>,
    logger: &dyn Logger,
    profile: &ServingProfile,
) -> BridgeEnd {
    let gate = FrameGate::new(MAX_IN_FLIGHT_FRAMES);
    let mut workers: Vec<JoinHandle<()>> = Vec::new();
    let end = loop {
        match source.next_frame() {
            Ok(FrameRead::End) => break BridgeEnd::EndOfInput,
            Err(error) => break BridgeEnd::ReadError(error.to_string()),
            Ok(FrameRead::Oversized) => {
                logger.log(&format!("{} proxy: frame exceeds {MAX_FRAME_BYTES} byte limit, dropped", profile.product_name));
            }
            Ok(FrameRead::Frame(frame)) if frame.is_empty() => {}
            Ok(FrameRead::Frame(frame)) => {
                gate.acquire();
                let slot = SlotRelease(Arc::clone(&gate));
                let (port, sink) = (Arc::clone(&port), Arc::clone(&sink));
                workers.retain(|worker| !worker.is_finished());
                workers.push(std::thread::spawn(move || {
                    forward_frame(port.as_ref(), &frame, sink.as_ref());
                    drop(slot);
                }));
            }
        }
    };
    for worker in workers {
        let _ = worker.join();
    }
    end
}
