//! The scan's open container, and the position matching done against it.

use super::position::{Kind, Position};
use super::Step;

/// One open container of the scan. It holds no path: only the positions its
/// path still matches, so each container costs the same however deep it sits
/// (a path copied into every child would cost the square of the depth on
/// bytes a peer controls).
pub(super) struct Container {
    pub(super) is_object: bool,
    /// An object at a dictionary position: its keys must be ASCII.
    pub(super) is_dictionary: bool,
    /// Indices into the positions whose steps match this container's path so
    /// far and continue below it; empty once no position can be reached below
    /// it.
    pub(super) live: Vec<usize>,
    /// The object's latest key, kept only when the object is a dictionary or
    /// `live` is not empty.
    pub(super) key: String,
    /// The array's current element index.
    pub(super) index: usize,
}

/// The kind of the value slot at the top container's current key or index,
/// when a listed identifier, integer, text or number position names it (a
/// dictionary position is checked when its object opens).
pub(super) fn value_kind(stack: &[Container], positions: &[Position]) -> Option<Kind> {
    let top = stack.last().filter(|top| !top.live.is_empty())?;
    // The value's path has `stack.len()` steps; its last step is index
    // `stack.len() - 1`.
    let last = stack.len() - 1;
    top.live.iter().map(|&p| &positions[p])
        .find(|p| p.kind != Kind::Dictionary && p.steps.len() == last + 1 && matches(&p.steps[last], top))
        .map(|p| p.kind)
}

/// Whether a position's step admits the parent's current key or index:
/// `AnyKey` admits every key, `AnyIndex` every index, any other step only
/// itself.
pub(super) fn matches(step: &Step, parent: &Container) -> bool {
    match step {
        Step::AnyKey => parent.is_object,
        Step::AnyIndex => !parent.is_object,
        Step::Key(name) => parent.is_object && parent.key == *name,
        Step::Index(i) => !parent.is_object && parent.index == *i,
    }
}
