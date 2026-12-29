//! `PooledClient`: the RAII guard that returns a connection to its pool.

use super::*;

/// RAII guard that returns the connection to the pool on drop.
/// Using raw pointer to Pool to avoid lifetime coupling (Pool is Arc-owned
/// and lives at least as long as any PooledClient in flight).
pub(super) struct PooledClient {
    pub(super) client: Option<Client>,
    pub(super) pool: *const Pool,
}

impl std::fmt::Debug for PooledClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Client does not implement Debug; surface only the liveness state.
        f.debug_struct("PooledClient")
            .field("connected", &self.client.is_some())
            .finish()
    }
}

impl PooledClient {
    pub(super) fn get_mut(&mut self) -> &mut Client {
        self.client.as_mut().unwrap()
    }

    /// Discard a connection that must not be returned to the pool (e.g. after
    /// a failed ROLLBACK). Notifies the pool that the capacity slot is free
    /// without putting the broken connection back into the available list.
    /// After this call the PooledClient holds no client; Drop is a no-op.
    pub(super) fn discard(mut self) {
        self.discard_in_place();
    }

    /// `discard` through a borrow: free the pool slot and drop the client,
    /// leaving this PooledClient empty (its Drop then does nothing). Used on
    /// a bracket connection still shared through `Arc<Mutex<_>>`.
    pub(super) fn discard_in_place(&mut self) {
        if let Some(client) = self.client.take() {
            // SAFETY: same invariant as Drop — pool pointer is valid for
            // the lifetime of any in-flight PooledClient.
            unsafe { (*self.pool).discard() }
            // Drop the broken client here (after freeing the pool slot)
            // so any TCP teardown happens outside the pool lock.
            drop(client);
        }
    }
}

impl Drop for PooledClient {
    fn drop(&mut self) {
        if let Some(client) = self.client.take() {
            // SAFETY: pool pointer comes from Arc<Pool> in PostgresStorage,
            // which outlives all PooledClient guards. No aliasing: checkin
            // takes the Mutex before mutating PoolState.
            unsafe { (*self.pool).checkin(client) }
        }
    }
}

// SAFETY: PooledClient holds a Client (Send) and a raw pointer to a Pool
// that is Send + Sync (Mutex-guarded). The pointer is never dereferenced
// except in Drop (single writer path through checkin's Mutex).
unsafe impl Send for PooledClient {}
