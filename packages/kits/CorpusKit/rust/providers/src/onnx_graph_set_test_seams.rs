//! `OnnxGraphSet::set_last_reattempt_for_test`.

use std::time::Duration;

use super::OnnxGraphSet;

impl OnnxGraphSet {
    /// Sets the stamp of the set's last engine re-attempt, a time on
    /// `reattempt_clock` (`deadline_test_seams::now`), or `None` for a set with
    /// a re-attempt due. It exists only for the integration program's
    /// engine-rule test (feature `test-seams`) and is absent from the shipped
    /// build.
    pub fn set_last_reattempt_for_test(&self, last: Option<Duration>) {
        self.lock().last_reattempt = last;
    }
}
