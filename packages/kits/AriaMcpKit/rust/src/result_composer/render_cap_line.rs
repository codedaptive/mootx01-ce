//! `render_cap_line`: the cap line of a truncated S1 or S2 surface.

/// Render the cap line appended to an S1 or S2 surface when the result set
/// is truncated at the given limit. Callers append this line when
/// `rows.len() == limit`; the composer does not append it automatically
/// because the caller owns the limit policy.
///
/// Format: "listing capped at N — narrow with <arg>"
pub fn render_cap_line(limit: usize, narrowing_arg: &str) -> String {
    format!("listing capped at {} \u{2014} narrow with {}", limit, narrowing_arg)
}
