//! palace_response_parsing — parses MemPalace tool responses the pump depends
//! on. Write ids come from the response; the pump verifies writes with
//! `get_drawer`, not search.
//!
//! Verified live (v3.3.3):
//!   add_drawer  → text block JSON `{ "success", "drawer_id", ... }`, and on a
//!                 duplicate `{ "success", "reason":"already_exists",
//!                 "drawer_id" }`. Either way `drawer_id` is present.
//!   get_drawer  → text block JSON `{ "drawer_id", "content", "wing", "room",
//!                 "metadata": {...} }`.
//!
//! These parsers take the already-extracted text block(s) (the MCP client
//! unwraps the `content: [{type:"text", text}]` envelope) and parse the inner
//! JSON. Pure and deterministic.

mod assigned_id_key;
mod palace_fetched_drawer;
mod palace_response_error;
mod parse_add_drawer_id;
mod parse_assigned_id;
mod parse_get_drawer;

pub use assigned_id_key::assigned_id_key;
pub use palace_fetched_drawer::PalaceFetchedDrawer;
pub use palace_response_error::PalaceResponseError;
pub use parse_add_drawer_id::parse_add_drawer_id;
pub use parse_assigned_id::parse_assigned_id;
pub use parse_get_drawer::parse_get_drawer;
