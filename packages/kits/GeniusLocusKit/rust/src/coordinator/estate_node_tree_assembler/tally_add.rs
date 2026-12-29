// Tally::add, the field-wise sum of two tallies. Tests: tally_add_tests.rs, mounted at the end of this file.

use super::tally::Tally;

impl Tally {
    pub(super) fn add(self, other: Tally) -> Tally {
        Tally { live: self.live + other.live, visible: self.visible + other.visible }
    }
}

#[cfg(test)]
#[path = "tally_add_tests.rs"]
mod tests;
