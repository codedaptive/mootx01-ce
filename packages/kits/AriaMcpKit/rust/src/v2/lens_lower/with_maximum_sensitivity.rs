//! `CoordinatorRecallLensLower::with_maximum_sensitivity`: a caller's
//! explicit ceiling.

use locus_kit::adjectives::AdjectiveSensitivity;

use super::CoordinatorRecallLensLower;

impl CoordinatorRecallLensLower {
    /// The lower for a caller with an explicit ceiling: keystones reads
    /// through the admission frame and drops every ranked drawer it hides.
    pub fn with_maximum_sensitivity(mut self, maximum_sensitivity: Option<AdjectiveSensitivity>) -> Self {
        self.maximum_sensitivity = maximum_sensitivity;
        self
    }
}
