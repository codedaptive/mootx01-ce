//! `render_empty_s2_listing`: the S2 empty listing header.

use super::ComposedResult;

/// Render the S2 empty listing header only.
pub fn render_empty_s2_listing(wing: &str, room: &str) -> ComposedResult {
    ComposedResult {
        text: format!("listing 0 memories in {} / {} — filing order, unranked", wing, room),
        structured: None,
    }
}
