//! ARIASessionProtocol — the static orientation string for
//! `moot_estate_status`.
//!
//! Open defect (`docs/reference/ARIA_MCP_INTERFACE.md` §12.1): the constant
//! is defined in `session_protocol/aria_session_protocol.rs` but no status
//! reply appends it yet.
//!
//! One item per file under `session_protocol/`; this file declares them and
//! re-exports each at its `crate::session_protocol::` path.

mod aria_session_protocol;
mod modes_status_section;

pub use aria_session_protocol::ARIA_SESSION_PROTOCOL;
pub use modes_status_section::modes_status_section;
