//! `children_of`: the wing's drawers under a directory path.

use super::vpath::vpath;
use locus_kit::drawer::Drawer;

/// The wing's drawers under the directory `path`.
pub(super) fn children_of<'a>(wing: &'a [(Drawer, String)], path: &str) -> Vec<&'a (Drawer, String)> {
    let pfx = if path.ends_with('/') { path.to_string() } else { format!("{path}/") };
    wing.iter().filter(|(_, r)| vpath(r).starts_with(&pfx)).collect()
}
