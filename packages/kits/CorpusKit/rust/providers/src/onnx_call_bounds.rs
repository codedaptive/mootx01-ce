use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
#[cfg(any(test, feature = "test-seams"))]
use std::sync::Arc;
use std::time::Duration;

/// Tests pass their own value; nothing reads a process-wide one.
#[derive(Clone)]
pub struct OnnxCallBounds {
    /// One `session.run`.
    pub run: Duration,
    timer: Timer,
}

/// How the caller waits out a bound.
#[derive(Clone)]
enum Timer {
    /// `Receiver::recv_timeout`: no timer thread, so a call that finishes in
    /// time leaves nothing behind.
    Live,
    /// The tests' timer: it returns when the test lets the bound pass.
    /// Compiled only for tests and the `test-seams` feature.
    #[cfg(any(test, feature = "test-seams"))]
    Fake(Arc<dyn Fn(Duration) + Send + Sync>),
}

impl OnnxCallBounds {
    /// The largest planned batch runs in well under a second; 30 seconds
    /// means the run is stuck, not slow.
    pub const LIVE_RUN: Duration = Duration::from_secs(30);

    pub fn live() -> Self {
        Self { run: Self::LIVE_RUN, timer: Timer::Live }
    }

    #[cfg(any(test, feature = "test-seams"))]
    pub fn with_fake_timer(run: Duration, fake: Arc<dyn Fn(Duration) + Send + Sync>) -> Self {
        Self { run, timer: Timer::Fake(fake) }
    }

    /// `bound` as the error texts print it: "30.0 seconds", the text Swift's
    /// `Duration` prints.
    pub(crate) fn describe(bound: Duration) -> String {
        format!("{:?} seconds", bound.as_secs_f64())
    }

    /// The first message on `receiver`, or `overran` once `bound` has passed;
    /// `None` when the live timer sees every other sender gone with no message
    /// (the call panicked). `sender` is the caller's own end: the live timer
    /// drops it so a panicked call is seen at once; the fake one sends
    /// `overran` on it, so a panicked call there still gets `overran`.
    pub(crate) fn first<M: Send + 'static>(&self, bound: Duration, sender: Sender<M>, receiver: Receiver<M>,
                                           overran: M) -> Option<M> {
        match &self.timer {
            Timer::Live => {
                drop(sender);
                match receiver.recv_timeout(bound) {
                    Ok(message) => Some(message),
                    Err(RecvTimeoutError::Timeout) => Some(overran),
                    Err(RecvTimeoutError::Disconnected) => None,
                }
            }
            #[cfg(any(test, feature = "test-seams"))]
            Timer::Fake(fake) => {
                let fake = Arc::clone(fake);
                // Detached: the test ends the fake's wait itself; a send after
                // the caller took the call's answer finds no receiver and is dropped.
                std::thread::spawn(move || {
                    fake(bound);
                    let _ = sender.send(overran);
                });
                receiver.recv().ok()
            }
        }
    }
}

#[cfg(test)]
#[path = "onnx_call_bounds_tests.rs"]
mod tests;
