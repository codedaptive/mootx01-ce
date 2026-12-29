//! `SharedWatchState`: a `VaultWatcher`'s watch state under its lock, with the
//! condvar that wakes the poll loop on `stop`.

use std::sync::{Arc, Condvar, Mutex};

use super::vault_watch_state::VaultWatchState;

/// The state and the condvar that wakes the poll loop on `stop`.
pub(super) type SharedWatchState = Arc<(Mutex<VaultWatchState>, Condvar)>;
