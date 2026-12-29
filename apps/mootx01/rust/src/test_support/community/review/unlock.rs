//! `unlock`: an elevated, unrestricted review unlock.

use locus_kit::adjectives::AdjectiveSensitivity as Sensitivity;

use crate::community::review::CommunityReviewUnlock;

pub fn unlock() -> CommunityReviewUnlock { CommunityReviewUnlock::new(Sensitivity::Elevated, false) }
