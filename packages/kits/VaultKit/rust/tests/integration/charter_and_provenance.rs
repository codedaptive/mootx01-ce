//! Tests for `_distilled_from` provenance and provenance tunnel target privacy.
//!
//! A factoid with a `_distilled_from` provenance tunnel must export such
//! that the vault note body contains NO `_distilled_from` link text. After
//! import, the factoid drawer content must be clean, and NO `_distilled_from`
//! tunnel may exist in the re-imported estate — the 1.1.x import path ignores
//! an old export's `distilled_from_sources` frontmatter key and reconstructs nothing.
//!
//! Export writes no `distilled_from_sources` key, so no exported note records
//! a provenance link to its source's wing and room. Two privacy tests cover
//! secret and restricted sources:
//!   - `provenance_tunnel_to_secret_drawer_absent_from_export`
//!   - `provenance_tunnel_to_restricted_drawer_absent_from_default_export`
//!
//! Every test writes and reads a real temp vault directory. The hint-drawer export test,
//! which provisions a GLK estate, is `charter_hint_export.rs` beside this file. The estate
//! and vault helpers these tests and `charter_hint_export.rs` use are in `../charter_support.rs`.
//! The tests live in the submodules below and share their tunnel and markdown-walk helpers in
//! `support.rs`.

mod support;
mod distilled_from;
mod import_ignores;
mod provenance_secret;
mod provenance_restricted;
