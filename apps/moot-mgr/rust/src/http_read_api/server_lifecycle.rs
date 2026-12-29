//! `HttpReadApi::start`, `stop` and `bound_port`: the loopback listener and its accept loop.

use std::net::{TcpListener, TcpStream};
use std::sync::atomic::Ordering;
use std::sync::Arc;

use super::defer_on_drop::defer_on_drop;
use super::send_shed_response::send_shed_response;
use super::server::HttpReadApi;

impl HttpReadApi {
    /// Bind the listening socket to 127.0.0.1:port and start the accept loop on a
    /// dedicated thread.
    pub fn start(self: Arc<Self>) -> std::io::Result<()> {
        let listener = TcpListener::bind(("127.0.0.1", self.requested_port))?;
        let bound = listener.local_addr()?.port();
        self.bound_port.store(bound, Ordering::SeqCst);
        self.running.store(true, Ordering::SeqCst);

        let this = Arc::clone(&self);
        let running = Arc::clone(&self.running);
        let gate = Arc::clone(&self.conn_gate);
        let handle = std::thread::Builder::new()
            .name("moot-mgr.HttpReadApi.accept".to_string())
            .spawn(move || {
                for stream in listener.incoming() {
                    if !running.load(Ordering::SeqCst) {
                        break;
                    }
                    match stream {
                        Ok(mut s) => {
                            // Admission (accept thread, NON-BLOCKING): check the
                            // connection cap. If the cap is reached, shed the
                            // connection immediately with HTTP 503 + Retry-After.
                            // The accept loop never parks inside the gate.
                            if !gate.try_enqueue() {
                                send_shed_response(&mut s);
                                continue;
                            }
                            // Bind the slot-release guard HERE on the accept thread,
                            // immediately after try_enqueue succeeds. If
                            // std::thread::Builder::spawn fails below (OS thread or
                            // resource limit), the closure passed to spawn is dropped
                            // with the Err — and this guard is dropped with it —
                            // releasing the slot automatically. No manual cleanup
                            // needed on the spawn-failure path.
                            //
                            // If spawn succeeds, the guard moves into the worker
                            // thread and releases the slot on any exit path:
                            // normal completion, panic, or read-timeout.
                            let gate_clone = Arc::clone(&gate);
                            let slot_guard = defer_on_drop(move || gate_clone.release());
                            let served = Arc::clone(&this);
                            // Serve each connection on its own thread so a slow
                            // peer never blocks the accept loop.
                            let spawn_result = std::thread::Builder::new()
                                .name("moot-mgr.HttpReadApi.conn".to_string())
                                .spawn(move || {
                                    // slot_guard is dropped (releasing the slot) on
                                    // any exit path from this closure: normal return,
                                    // panic, or read-timeout. The named binding is
                                    // required — an unbound defer_on_drop(...) would
                                    // drop immediately at the let site.
                                    let _slot_guard = slot_guard;
                                    served.serve(s);
                                });
                            if let Err(e) = spawn_result {
                                // Spawn failed (OS thread/resource limit). The closure
                                // above (and slot_guard) was dropped by the Err
                                // destructor, so the gate slot is already released.
                                // The stream moved into the spawn closure is dropped with it,
                                // closing the connection from our side.
                                eprintln!("moot-mgr: worker thread spawn failed: {e}");
                            }
                        }
                        Err(_) => {
                            if !running.load(Ordering::SeqCst) {
                                break;
                            }
                        }
                    }
                }
            })?;
        *self.accept_thread.lock().unwrap() = Some(handle);
        Ok(())
    }

    /// Stop accepting connections and stop the lane keep-alive. Idempotent.
    ///
    /// Closing the loopback listener is achieved by flipping `running` and poking
    /// the listener with a throwaway loopback connection so `incoming()` wakes and
    /// observes the flag.
    pub fn stop(&self) {
        self.lane_keep_alive.stop();
        self.running.store(false, Ordering::SeqCst);
        let port = self.bound_port.load(Ordering::SeqCst);
        if port != 0 {
            let _ = TcpStream::connect(("127.0.0.1", port));
        }
        if let Some(handle) = self.accept_thread.lock().unwrap().take() {
            let _ = handle.join();
        }
    }

    /// The port the listener is bound to (resolves an OS-assigned port).
    pub fn bound_port(&self) -> u16 {
        let bound = self.bound_port.load(Ordering::SeqCst);
        if bound != 0 {
            bound
        } else {
            self.requested_port
        }
    }
}
