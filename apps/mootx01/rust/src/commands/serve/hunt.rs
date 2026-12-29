//! commands/serve/hunt.rs — `hunt`, the first free port in a range.

use super::port_free::port_free;

/// First free port in [start, start+range], or None.
pub(super) fn hunt(start: u16, range: u16) -> Option<u16> {
    (start..=start.saturating_add(range)).find(|&p| port_free(p))
}
