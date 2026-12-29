// autonomic_governor/governor_thread_impl.rs
//
// Inherent impl of `GovernorThread`.

use std::thread::JoinHandle;

use super::{GovernorStop, GovernorThread};
use super::panic_message::panic_message;

impl GovernorThread {
    /// A clone of the stop signal for this loop. Lets a host stop the loop from
    /// elsewhere without keeping the handle.
    pub fn stop_signal(&self) -> GovernorStop {
        self.stop.clone()
    }

    /// Request the loop to stop after its current tick. Non-blocking and idempotent.
    /// Call `join` to wait for the thread to exit.
    pub fn stop(&self) {
        self.stop.stop();
    }

    /// True when the loop's thread has exited, or when `join` has already run.
    pub fn is_finished(&self) -> bool {
        self.handle.as_ref().map_or(true, JoinHandle::is_finished)
    }

    /// Wait for the loop's thread to exit. Does not request a stop itself.
    ///
    /// Returns `Err` with the panic message if the loop thread panicked. The first
    /// call's result is cached, so every later call returns that same result.
    pub fn join(&mut self) -> Result<(), String> {
        if let Some(handle) = self.handle.take() {
            self.outcome = Some(handle.join().map_err(|payload| panic_message(&*payload)));
        }
        self.outcome.clone().unwrap_or(Ok(()))
    }

    /// Request a stop, then wait for the loop's thread to exit.
    ///
    /// After this returns `Ok`, no governor thread for this loop is running.
    pub fn stop_and_join(&mut self) -> Result<(), String> {
        self.stop();
        self.join()
    }
}
