//! `offered_action_drawers`: the drawers whose review-mark actions a session
//! offers. Session generation builds its actions from them, and the Community
//! review accepts an action only for one of them, so the two never disagree.
//! Twin of Swift `CommunityReviewEngine.offeredActionDrawers`.

use super::DrawerInput;

/// The most actions one session offers.
const ACTION_CAP: usize = 20;

/// The active drawers (not tombstoned, not added by a `system:` origin), sorted
/// by id ascending, first 20.
pub(crate) fn offered_action_drawers(drawers: &[DrawerInput]) -> Vec<&DrawerInput> {
    let mut offered: Vec<&DrawerInput> = drawers
        .iter()
        .filter(|d| d.tombstoned_at.is_none() && !d.added_by.as_deref().unwrap_or("").starts_with("system:"))
        .collect();
    offered.sort_by(|a, b| a.id.cmp(&b.id));
    offered.truncate(ACTION_CAP);
    offered
}

#[cfg(test)]
#[path = "offered_action_drawers_tests.rs"]
mod tests;
