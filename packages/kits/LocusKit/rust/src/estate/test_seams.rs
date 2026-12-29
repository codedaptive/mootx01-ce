use super::{Estate, RecallInternalRead};

impl Estate {
    /// TEST-ONLY: arm the single-use `recall` internal-read fault seam so the
    /// next `recall` forces `read` to fail, surfacing its named degraded
    /// stage without a genuinely-broken store. `recall` consumes and clears
    /// the seam, so a subsequent recall behaves normally. Never call in
    /// production code.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn set_test_force_internal_read_error(&self, read: Option<RecallInternalRead>) {
        let v = read.map(|r| r as u8).unwrap_or(0);
        self.test_force_internal_read_error
            .store(v, std::sync::atomic::Ordering::SeqCst);
    }

    /// TEST-ONLY: arm the single-use `seal_expunge_orphan_audit` fault seam.
    ///
    /// When armed, the next call to `seal_expunge_orphan_audit` on this estate
    /// returns `LocusKitError::InvalidContent("forced orphan-seal failure")` and
    /// clears the flag. This drives the double-failure path in GLK's `expunge`
    /// coordinator: a step-2 vector delete failure followed by an orphan-seal
    /// failure. Never call in production code.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn set_test_force_orphan_seal_error(&self, should_fail: bool) {
        self.test_force_orphan_seal_error
            .store(should_fail, std::sync::atomic::Ordering::SeqCst);
    }

    /// TEST-ONLY: consume the orphan-seal fault seam — returns `true` if a
    /// fault was armed (and clears it), `false` otherwise. Called once at the
    /// start of `seal_expunge_orphan_audit` in `estate_verbs/expunge_audit.rs`.
    #[cfg(any(test, feature = "test-seams"))]
    pub(crate) fn take_test_force_orphan_seal_error(&self) -> bool {
        self.test_force_orphan_seal_error
            .swap(false, std::sync::atomic::Ordering::SeqCst)
    }

    /// TEST-ONLY: consume the seam — return the armed fault (if any) and clear
    /// it. Called once at the top of `recall`.
    #[cfg(any(test, feature = "test-seams"))]
    pub(crate) fn take_test_force_internal_read_error(&self) -> Option<RecallInternalRead> {
        let v = self
            .test_force_internal_read_error
            .swap(0, std::sync::atomic::Ordering::SeqCst);
        match v {
            1 => Some(RecallInternalRead::LiveRows),
            2 => Some(RecallInternalRead::RoomFingerprints),
            3 => Some(RecallInternalRead::RoomDrawerRead),
            4 => Some(RecallInternalRead::BitmapEval),
            5 => Some(RecallInternalRead::TraceWrite),
            _ => None,
        }
    }
}
