//! `Pool` and `PoolState`: the fixed-size lazy connection pool, its construction, checkin and close.

use super::*;

// ─────────────────────────────────────────────────────────────────────
// Connection pool.
//
// Semantics:
//   - Fixed size from `pool_size`; connections created lazily up to that cap
//   - Checkout: try idle slot first, then lazy-create if in_use < pool_size,
//     else block (Condvar::wait_timeout) for connection_timeout_secs, then
//     return Err(StorageError::PoolExhausted { timeout_secs })
//   - Checkin: if closed, drop connection; if waiter pending, notify; else
//     return to idle vec and notify (notify_all wakes blocked checkouts)
//   - Close: set is_closed, drop all idle connections, notify_all so blocked
//     checkouts wake and return Err(BackendUnavailable)
//   - idle_timeout: accepted and stored to match the Swift config surface, but
//     not used to reap or refresh connections.
// ─────────────────────────────────────────────────────────────────────

pub(super) struct PoolState {
    /// Idle connections available for checkout.
    pub(super) available: Vec<Client>,
    /// Number of connections currently checked out (in active use).
    pub(super) in_use: usize,
    /// True after close() is called; new checkouts return BackendUnavailable.
    pub(super) is_closed: bool,
    /// The postgres:// URL used to open new connections.
    pub(super) connection_string: String,
    /// The estate schema (`ESTATE_SCHEMA_NAME`) pinned first on the
    /// search_path of every new connection.
    pub(super) schema: String,
    /// True once a connection of this pool has seen the estate schema exist
    /// (found or created). Until then each new connection checks for it and
    /// creates it if absent; after, a new connection only pins search_path.
    pub(super) schema_ready: bool,
    /// Maximum total connections (available + in_use).
    pub(super) pool_size: usize,
    /// Timeout for blocked checkout, in seconds. Fractional seconds allowed.
    pub(super) connection_timeout_secs: f64,
}

pub(super) struct Pool {
    pub(super) state: Mutex<PoolState>,
    /// Notified whenever a connection is returned or the pool is closed,
    /// so blocked checkout threads can re-evaluate.
    pub(super) condvar: Condvar,
    pub(super) secret_forms: Arc<PostgresSecretForms>,
}

// ──────────────────────────────────────────────────────────────────────────

impl Pool {
    pub(super) fn new(
        connection_string: String,
        schema: String,
        pool_size: usize,
        connection_timeout_secs: f64,
        // Accepted to match the Swift config surface; not used to reap or refresh connections.
        _idle_timeout_secs: f64,
    ) -> Self {
        Pool {
            secret_forms: Arc::new(PostgresSecretForms::new(&connection_string)),
            state: Mutex::new(PoolState {
                available: Vec::new(),
                in_use: 0,
                is_closed: false,
                connection_string,
                schema,
                schema_ready: false,
                pool_size,
                connection_timeout_secs,
            }),
            condvar: Condvar::new(),
        }
    }

    /// Return a connection to the pool. If the pool is closed, drop the
    /// connection. If waiters are blocked, notify_all to wake them.
    pub(super) fn checkin(&self, client: Client) {
        let mut guard = self.state.lock().unwrap();
        guard.in_use -= 1;
        if guard.is_closed {
            // Pool is closing — drop the connection and do not return it.
            drop(client);
            self.condvar.notify_all();
            return;
        }
        guard.available.push(client);
        // notify_all wakes every blocked checkout; at most one will win the idle slot.
        self.condvar.notify_all();
    }

    /// Discard a connection that is in a broken state and must not be
    /// returned to the available pool (e.g. after a failed ROLLBACK).
    /// Decrements `in_use` so the pool capacity slot is freed, then
    /// notifies waiters. The caller is responsible for dropping the client.
    /// On a rollback failure the connection is released without being returned to the pool.
    pub(super) fn discard(&self) {
        let mut guard = self.state.lock().unwrap();
        guard.in_use -= 1;
        self.condvar.notify_all();
    }

    /// Close the pool. All idle connections are dropped. Blocked checkouts
    /// will wake and return Err(BackendUnavailable).
    pub(super) fn close(&self) {
        let mut guard = self.state.lock().unwrap();
        guard.is_closed = true;
        // Drop all idle connections.
        guard.available.clear();
        // Wake all blocked checkouts; they will see is_closed = true and return
        // BackendUnavailable.
        self.condvar.notify_all();
    }
}
