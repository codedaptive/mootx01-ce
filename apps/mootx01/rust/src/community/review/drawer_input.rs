//! `drawer_input`: an estate drawer as the review engine reads it.

use locus_kit::drawer::Drawer;
use persistence_kit::timestamp::format_iso8601;

use crate::review::DrawerInput;

/// A drawer as the engine reads it; its dates as fixed-width ISO-8601 text,
/// which the engine orders as strings.
pub(super) fn drawer_input(drawer: &Drawer) -> DrawerInput {
    DrawerInput {
        id: drawer.id.clone(),
        subject: drawer.subject.clone(),
        content: drawer.content.clone(),
        filed_at: format_iso8601(drawer.filed_at),
        tombstoned_at: drawer.tombstoned_at.map(format_iso8601),
        added_by: Some(drawer.added_by.clone()),
    }
}

#[cfg(test)] #[path = "drawer_input_tests.rs"] mod tests;
