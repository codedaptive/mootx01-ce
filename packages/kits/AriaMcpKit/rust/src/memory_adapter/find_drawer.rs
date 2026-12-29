//! `find_drawer`: the visible drawer at a path in an already-read wing.

use super::path_to_room::path_to_room;
use locus_kit::drawer::Drawer;

/// The visible drawer at `path` in an already-read wing.
pub(super) fn find_drawer<'a>(wing: &'a [(Drawer, String)], path: &str) -> Option<&'a Drawer> {
    let room = path_to_room(path);
    wing.iter().find(|(_, r)| *r == room).map(|(d, _)| d)
}
