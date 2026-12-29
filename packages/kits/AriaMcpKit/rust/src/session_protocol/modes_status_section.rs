//! `modes_status_section`: the modes section of the status protocol text.

/// Render the modes section of the status protocol text.
///
/// Calls `MootMode::status_line()` on each mode (the single canonical renderer
/// for this surface).
///
/// The section is rendered at call time rather than stored as a const so that
/// it follows the mode registry instead of a second hand-typed copy. The
/// shared fixture `Tests/Conformance/modes_status_section_fixture.json`,
/// checked by `modes_tests.rs`, pins the rendered output byte for byte.
pub fn modes_status_section() -> String {
    use crate::mode_registry::MootMode;
    let lines: Vec<String> = MootMode::all_cases()
        .iter()
        .map(|m| format!("  {}", m.status_line()))
        .collect();
    // The leading \n is part of the fixture-pinned text.
    format!(
        "\nmodes (advisory bundles \u{2014} add mode:\"Recall=Auto\" etc. to any call):\
         \n{}\
         \n  \u{2014} Modes change session defaults (e.g. Recall=Auto sets answer:auto on search).\
         \n  \u{2014} Add teachme:true to moot_estate_status for variants and decision guidance.",
        lines.join("\n")
    )
}
