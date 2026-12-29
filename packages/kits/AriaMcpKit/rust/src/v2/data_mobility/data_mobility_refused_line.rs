//! `data_mobility_refused_line`: the stderr line that records why a
//! data-mobility call was refused.

/// The stderr line for a refused data-mobility call: the tool and the
/// refusal's cause. Swift's twin is the `Logging.stderr.log` line in
/// `AriaV2DataMobility.swift`. The cause never goes on the wire; the reply
/// keeps its fixed text.
pub fn data_mobility_refused_line(tool: &str, cause: &str) -> String {
    format!("[aria-mcp] {tool} refused: {cause}")
}
