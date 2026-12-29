//! `RETIRED_TOOL_NAMES`: the tool names every grant path filters out.

/// Tool names retired from the installer authorization inventory. This is a
/// defensive floor applied to whatever tool list is built from the linked server.
/// The linked projection does not carry a retired name; the filter guards
/// against a future regression where a retired name re-enters the projection by
/// mistake. Mirrors Swift `PermissionsWriter.retiredToolNames`.
pub(super) const RETIRED_TOOL_NAMES: &[&str] = &[
    "moot_file_packet",
    "moot_packet_get",
    "moot_packet_list",
    "moot_packet_lineage",
];
