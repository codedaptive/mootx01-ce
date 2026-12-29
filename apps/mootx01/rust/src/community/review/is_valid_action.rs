//! `is_valid_action`: whether an action id is one the review engine gives for
//! the session's drawers.

use locus_kit::drawer::Drawer;

use super::drawer_input::drawer_input;
use crate::review::{derive_id, offered_action_drawers, DrawerInput};

/// Whether `action` is the engine's action id for one of the drawers the
/// session offers actions for (`offered_action_drawers`: active, by id, the
/// first 20).
pub(super) fn is_valid_action(action: &str, session_id: &str, drawers: &[Drawer]) -> bool {
    let inputs: Vec<DrawerInput> = drawers.iter().map(drawer_input).collect();
    offered_action_drawers(&inputs).iter().any(|d| derive_id(&["action", session_id, &d.id]) == action)
}

#[cfg(test)] #[path = "is_valid_action_tests.rs"] mod tests;
