//! `Pool::checkout`: an idle connection, a new one under the cap, or a bounded wait.

use super::*;

impl Pool {
    /// Check out one connection from the pool. Blocks up to
    /// `connection_timeout_secs` when the pool is at capacity.
    /// Returns Err(PoolExhausted) on timeout, Err(BackendUnavailable) if
    /// the pool has been closed.
    pub(super) fn checkout(&self) -> StorageResult<PooledClient> {
        let mut guard = self.state.lock().unwrap();

        // Closed before we even started — refuse immediately.
        if guard.is_closed {
            return Err(StorageError::BackendUnavailable {
                reason: "pool closed".into(),
            });
        }

        // Try an idle connection first.
        if let Some(client) = guard.available.pop() {
            guard.in_use += 1;
            return Ok(PooledClient {
                client: Some(client),
                pool: self as *const Pool,
            });
        }

        // Lazy creation: if we haven't hit the cap, open a new connection.
        if guard.in_use < guard.pool_size {
            guard.in_use += 1;
            // Release the lock during real I/O so other threads aren't blocked.
            let conn_str = guard.connection_string.clone();
            let schema = guard.schema.clone();
            let ensure_schema = !guard.schema_ready;
            drop(guard);
            match Self::open_connection(&conn_str, &schema, ensure_schema) {
                Ok(client) => {
                    if ensure_schema {
                        self.state.lock().unwrap().schema_ready = true;
                    }
                    return Ok(PooledClient {
                        client: Some(client),
                        pool: self as *const Pool,
                    });
                }
                Err(e) => {
                    let mut g = self.state.lock().unwrap();
                    g.in_use -= 1;
                    self.condvar.notify_all();
                    return Err(e.redacted(&self.secret_forms));
                }
            }
        }

        // Pool is full — block until a connection is returned or we time out.
        // A checked-in connection (or close) wakes us via Condvar notify_all.
        let timeout_secs = guard.connection_timeout_secs;
        let timeout = Duration::from_secs_f64(timeout_secs);
        let deadline = std::time::Instant::now() + timeout;

        loop {
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            if remaining.is_zero() {
                // Timeout expired: report pool exhaustion.
                return Err(StorageError::PoolExhausted { timeout_secs });
            }
            let (new_guard, wait_result) = self.condvar.wait_timeout(guard, remaining).unwrap();
            guard = new_guard;

            if guard.is_closed {
                return Err(StorageError::BackendUnavailable {
                    reason: "pool closing".into(),
                });
            }

            // Try idle slot first.
            if let Some(client) = guard.available.pop() {
                guard.in_use += 1;
                return Ok(PooledClient {
                    client: Some(client),
                    pool: self as *const Pool,
                });
            }

            // Spurious wake with no connection available — loop if time remains.
            if wait_result.timed_out() {
                return Err(StorageError::PoolExhausted { timeout_secs });
            }
        }
    }
}
