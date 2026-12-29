//! Moot Mode registry — the five-mode roster, variant sets, and declaration parsing.
//!
//! ## What a mode is
//!
//! A mode is a named tool bundle (Recall / Filing / Lenses / Vault / Curator)
//! that tells an AI where to look first and lets a client that supports deferred
//! tool loading preload only the active bundle. Modes are ADVISORY and fail-open:
//! every tool keeps working in every mode.
//!
//! ## Mode declaration grammar
//!
//! The MCP `mode` argument carries a declaration string:
//!   `"Recall=Auto"` — mode name + variant
//!   `"Recall"`       — bare name, advisory only
//!
//! ## Fail-open contract
//!
//! Unknown mode names and unknown variants are ACCEPTED but IGNORED, with a hint
//! line appended to the response. This is fail-open by spec design — in deliberate
//! contrast to the `answer` arg, which is fail-closed (unknown value → invalidParams).
//!
//! ## Recall variants
//!
//! Recall is the only mode with declared variants that change behavior:
//!   Recall=Auto    → answer:"auto" session default for moot_memory_search
//!   Recall=Rows    → answer:"never" session default (rows-only, current default)
//!   Recall=Answer  → answer:"always" session default

// The mode roster and its impl parts (names, tool bundles, status line).
mod moot_mode;
mod moot_mode_names;
mod moot_mode_status_line;
mod moot_mode_tools;
pub use moot_mode::MootMode;

// Recall variants.
mod recall_variant;
mod recall_variant_impl;
pub use recall_variant::RecallVariant;

// Mode declaration.
mod mode_declaration;
mod mode_declaration_impl;
pub use mode_declaration::ModeDeclaration;
