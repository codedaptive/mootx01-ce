use std::process::{Child, ChildStdin};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, Weak};
use crate::protocol::{write_frame, WorkerRequest};
use super::{crash_signal_if_ended, Ending, MootAIModelChild, Shared};

/// Child `serial`'s writer: every queued request as one frame, in order. A
/// failed write ends the child (by itself, when it has exited).
pub(super) fn write_frames(shared: Weak<Shared>, serial: u64, process: Arc<Mutex<Child>>, mut stdin: ChildStdin,
                queue: Receiver<WorkerRequest>) {
    for request in queue {
        if let Err(error) = write_frame(&mut stdin, &request) {
            drop(stdin);
            let crash = crash_signal_if_ended(&process, MootAIModelChild::ENDED_WITHIN);
            if let Some(shared) = shared.upgrade() {
                let child = MootAIModelChild { shared };
                let mut st = child.lock();
                child.child_ended(&mut st, serial, &format!("write failed: {error}"), crash, Ending::Death);
                child.release(st);
            }
            return;
        }
    }
}
