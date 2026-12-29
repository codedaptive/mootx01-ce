use std::io::BufReader;
use std::process::{Child, ChildStdout};
use std::sync::{Arc, Mutex, Weak};
use crate::protocol::{read_frame_or_fault, FrameFault, WorkerResponse};
use super::{crash_signal_if_ended, Ending, MootAIModelChild, Shared};

/// Child `serial`'s reader: every frame, in order, then how the pipe ended. A
/// frame that is not one of this protocol is a protocol fault of a child
/// still running; an end of file or a failed read is the child's death.
pub(super) fn read_frames(shared: Weak<Shared>, serial: u64, process: Arc<Mutex<Child>>, stdout: ChildStdout) {
    let mut stdout = BufReader::new(stdout);
    loop {
        let (reason, crash, fault) = match read_frame_or_fault::<WorkerResponse>(&mut stdout) {
            Ok(Some(response)) => {
                let Some(shared) = shared.upgrade() else { return };
                MootAIModelChild { shared }.received(serial, response);
                continue;
            }
            Ok(None) => ("pipe ended: end of file".to_string(), crash_signal_if_ended(&process, MootAIModelChild::ENDED_WITHIN), false),
            Err(FrameFault::PipeEnded(error)) => (format!("pipe ended: {error}"),
                crash_signal_if_ended(&process, MootAIModelChild::ENDED_WITHIN), false),
            Err(FrameFault::Invalid(error)) => (format!("answered out of protocol: {error}"), None, true),
        };
        if let Some(shared) = shared.upgrade() {
            let child = MootAIModelChild { shared };
            let mut st = child.lock();
            child.child_ended(&mut st, serial, &reason, crash, if fault { Ending::ProtocolFault } else { Ending::Death });
            child.release(st);
        }
        return;
    }
}
