/// The derived-signal maintenance receipt as a write reply carries it: a
/// receipt key that echoes a sent argument goes. On `moot_reindex`, `scope`
/// and `lanes` appear only when the call omitted them, and `topics` (always
/// `cycle`, not an argument there) is always present. On the palace and JSON
/// imports, `topics` appears only when the call omitted it, and `scope`
/// (`import`) and `lanes` (`all`), which the imports fix, are always present.
/// The receipt the server stores for `moot_rebuild_status` keeps all three;
/// it is built by the data-mobility authority, not here.
pub struct V2MaintenanceReply;
