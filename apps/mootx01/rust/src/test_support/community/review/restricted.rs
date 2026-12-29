//! `restricted`: an elevated review unlock that admits only public drawers.

use locus_kit::adjectives::AdjectiveSensitivity as Sensitivity;

use crate::community::review::CommunityReviewUnlock;

pub fn restricted() -> CommunityReviewUnlock { CommunityReviewUnlock::new(Sensitivity::Elevated, true) }
