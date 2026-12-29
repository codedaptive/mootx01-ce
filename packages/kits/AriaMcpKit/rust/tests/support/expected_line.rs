//! The frozen PostgreSQL refusal line both `frozen_postgres_refusal_line_tests`
//! halves compare against, the unit one and the integration one.

/// The exact line both ports print, copied from
/// `apps/aria-mcp-server/Sources/aria-mcp/AriaMCPMain+FrozenPostgreSQLRefusal.swift`
/// (`frozenPostgreSQLRefusal`) and `docs/reference/ARIA_MCP_SPEC.md` §7.3.
/// Written out here, not read from the constant, so a change to either port's
/// text fails this test.
pub const EXPECTED_LINE: &str = "ARIA_MCP fatal: frozen PostgreSQL open refused: a frozen serve never writes, and this open writes the estate's schema, manifest defaults and recall migrations before it serves";
