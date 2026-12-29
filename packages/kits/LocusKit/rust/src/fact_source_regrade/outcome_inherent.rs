use super::*;

impl Outcome {
    /// The line the local store and the seam log after a re-grade, the three
    /// counts; `None` when it demoted nothing and its floor held nothing up,
    /// which is not logged.
    pub fn summary(&self) -> Option<String> {
        if self.demoted == 0 && self.held_up == 0 { return None; }
        Some(format!("{} fact(s) re-graded, {} accepted fact(s) contested, {} fact(s) held at their filed-access floor",
            self.regraded, self.demoted, self.held_up))
    }
}
