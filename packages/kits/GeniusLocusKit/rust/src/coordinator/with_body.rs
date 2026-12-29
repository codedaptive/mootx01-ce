//! `with_body`: `drawer` carrying `body`: the pool row (read without its body) with the late body
//! set.

use super::*;

/// `drawer` carrying `body`: the pool row (read without its body) with the
/// late body set.
pub(super) fn with_body(drawer: &Drawer, body: &str) -> Drawer {
    let mut row = drawer.clone();
    row.content = body.to_string();
    row
}
