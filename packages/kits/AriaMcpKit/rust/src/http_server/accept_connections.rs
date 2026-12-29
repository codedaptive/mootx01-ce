//! [`accept_connections`]: the accept thread's loop.

use std::sync::atomic::Ordering;

use serving_lib::shed_response;

use super::connection_context::ConnectionContext;
use super::serve_connection::serve_connection;
use super::write_serving_response::write_serving_response;
use super::{accept_wait, GLOBAL_SHED_COUNTER};

/// The accept thread's loop: takes each connection `waiter` yields, sheds it
/// with 503 or hands it to a worker thread, and ends when the stop flag is set
/// or `connection_limit` is reached. Dropping `waiter` at the end closes the
/// listener on this thread.
pub(super) fn accept_connections(
    mut waiter: accept_wait::AcceptWait,
    context: ConnectionContext,
    connection_limit: Option<usize>,
) {
    let mut accepted = 0usize;
    while let Some(mut stream) = waiter.next_connection() {
        accepted += 1;
        // Compute once, before the shed-or-spawn branch, so both paths end the
        // loop on the same count.
        let at_limit = connection_limit.map_or(false, |n| accepted >= n);

        // Phase 1 (accept thread, NON-BLOCKING): depth check only. try_enqueue
        // increments `admitted` and returns false immediately when the gate is
        // at capacity — it never blocks on the Condvar. This means the accept
        // loop always processes connections promptly and can shed overflow
        // inline with a 503, rather than parking inside the Mutex and pushing
        // overflow into the OS TCP backlog.
        if context.gate.try_enqueue() {
            let worker = context.clone();
            std::thread::spawn(move || serve_connection(stream, worker));
        } else {
            GLOBAL_SHED_COUNTER.fetch_add(1, Ordering::Relaxed);
            write_serving_response(&mut stream, &shed_response());
        }

        // For the bounded variant (connection_limit = Some(n)): exit the accept
        // loop after n connections so the caller's join returns. The spawned
        // worker holds its own Arcs and finishes independently.
        if at_limit {
            break;
        }
    }
}
