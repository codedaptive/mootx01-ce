//! `Inner`'s auto-checkpoint thresholds, resting and in a bulk-write bracket.

use super::*;

impl Inner {
    /// The auto-checkpoint threshold once every bulk-write bracket is closed: the
    /// deferred one while a deferred bracket is open, else the default.
    pub(super) fn resting_checkpoint_pages(&self) -> i64 {
        if self.deferred_depth > 0 { self.deferred_pages } else { WAL_AUTOCHECKPOINT_PAGES }
    }

    /// The auto-checkpoint threshold while a bulk-write bracket is open: an enclosing deferred
    /// bracket's bound, else `BULK_WRITE_WAL_PAGES`.
    pub(super) fn bulk_checkpoint_pages(&self) -> i64 {
        if self.deferred_depth > 0 { self.deferred_pages } else { BULK_WRITE_WAL_PAGES }
    }
}
