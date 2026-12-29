//! The frozen-open refusal messages, one per backend. They share a file because
//! they are one family: the exact text each frozen open refuses with before it
//! writes anything.

pub const FROZEN_SQLITE_FIRST_RUN_REFUSED: &str = "frozen SQLite open requires an existing estate";

pub const FROZEN_POSTGRES_OPEN_REFUSED: &str = "ARIA_MCP fatal: frozen PostgreSQL open refused: a frozen serve never writes, and this open writes the estate's schema, manifest defaults and recall migrations before it serves";
