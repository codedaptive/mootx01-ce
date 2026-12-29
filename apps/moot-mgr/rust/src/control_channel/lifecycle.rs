//! `ControlChannel::new`, `start` and `stop`: the listener and its accept thread.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use interprocess::local_socket::prelude::*;
use interprocess::local_socket::ListenerNonblockingMode;

use super::bind_listener::bind_listener;
use super::serve::serve;
use super::ControlChannel;
use crate::http_read_api::HttpReadApi;

impl ControlChannel {
    /// Create the control channel.
    pub fn new(api: Arc<HttpReadApi>, socket_path: impl Into<String>) -> Self {
        ControlChannel {
            api,
            socket_path: socket_path.into(),
            running: Arc::new(AtomicBool::new(false)),
            accept_thread: Mutex::new(None),
            #[cfg(test)]
            accept_hook: Mutex::new(None),
        }
    }

    /// Create the listener (UDS bound, chmod'd 0600, then listening on Unix /
    /// named pipe with the default DACL on Windows) and begin accepting connections
    /// on a dedicated thread. On Unix, nonblocking setup or thread spawn failure
    /// triggers a best-effort unlink of the socket path.
    pub fn start(&self) -> std::io::Result<()> {
        let listener = bind_listener(&self.socket_path)?;
        // Only the listener stays nonblocking: the loop checks `running` before each accept
        // and serves every accepted connection without a wakeup connection. On Windows, a
        // named-pipe "poke" races accept and can leave it blocked. `serve` sets each accepted
        // stream blocking before reading the request.
        if let Err(error) = listener.set_nonblocking(ListenerNonblockingMode::Accept) {
            #[cfg(unix)]
            let _ = std::fs::remove_file(&self.socket_path);
            return Err(error);
        }
        self.running.store(true, Ordering::SeqCst);

        let api = Arc::clone(&self.api);
        let running = Arc::clone(&self.running);
        let socket_path = self.socket_path.clone();
        #[cfg(test)]
        let accept_hook = self.accept_hook.lock().unwrap().clone();
        let handle = std::thread::Builder::new()
            .name("moot-mgr.ControlChannel.accept".to_string())
            .spawn(move || {
                loop {
                    if !running.load(Ordering::SeqCst) {
                        break;
                    }
                    match listener.accept() {
                        Ok(s) => {
                            // Test-only: hold an accepted connection before serving it.
                            #[cfg(test)]
                            if let Some(hook) = &accept_hook {
                                hook();
                            }
                            serve(&api, s);
                            // Test-only: `serve` has returned. No reply or close is guaranteed: a failed read
                            // sends none, and write errors are ignored. Compiled out of production.
                            #[cfg(test)]
                            api.note_control_served();
                        }
                        // No client waiting (nonblocking). Sleep briefly, then
                        // re-check `running`: the idle loop observes stop within
                        // one tick, apart from scheduling delay.
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(std::time::Duration::from_millis(20));
                        }
                        // Any other accept error is retried at once, with no
                        // sleep. A persistent error therefore spins this loop
                        // until `running` clears.
                        Err(_) => continue,
                    }
                }
                // Best-effort cleanup of the Unix socket file on loop exit so a
                // restart binds cleanly (no-op on Windows, where the named pipe
                // is released when the listener drops).
                let _ = std::fs::remove_file(&socket_path);
            });
        let handle = match handle {
            Ok(handle) => handle,
            Err(error) => {
                #[cfg(unix)]
                let _ = std::fs::remove_file(&self.socket_path);
                return Err(error);
            }
        };
        *self.accept_thread.lock().unwrap() = Some(handle);
        Ok(())
    }

    /// Stop accepting and remove the socket file. Idempotent.
    ///
    /// The idle accept loop checks `running` before each nonblocking accept, at most
    /// one poll tick apart except for scheduling delay. No pathname wakeup is needed
    /// (nor would one be reliable on Windows named pipes). A connection accepted after
    /// stop clears `running` is still served inline: the join waits for its read,
    /// dispatch, and response write. Only the read has a two-second deadline; this is
    /// not a whole-request time bound.
    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
        if let Some(handle) = self.accept_thread.lock().unwrap().take() {
            let _ = handle.join();
        }
        let _ = std::fs::remove_file(&self.socket_path);
    }
}
