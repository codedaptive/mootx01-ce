//! `is_list_line`: whether a line is a list item.

use crate::shape::scan_bullet_lead;

/// Return true if `line` starts with a list bullet or numbered item.
///
/// Mirrors Python `_is_list_line(line) = bool(BULLET_LEAD.match(line))`.
pub fn is_list_line(line: &str) -> bool {
    scan_bullet_lead(line)
}
