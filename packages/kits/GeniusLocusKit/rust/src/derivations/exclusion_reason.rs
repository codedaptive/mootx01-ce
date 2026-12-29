//! The qualified-exclusion reason grammar a typed fact result carries in
//! `coverage.reason`: one grammar for both writers, both receivers and both
//! coverage checks. Shared fixture:
//! `Tests/Fixtures/adr032033/P14-exclusion-reasons.json`.
//!
//! ```text
//! reason     = exclusions / legacy / routing
//! exclusions = "qualified-exclusions-v2:" clause *( ";" clause )
//! legacy     = "qualified-exclusions-v1:" whole *( ";" whole )   ; read only
//! routing    = "qualified-routing-v3:" JSON [ (exclusions-string / null), selections ]
//! clause     = whole / scoped
//! whole      = digest "=" shapes
//! scoped     = digest "@" range *( "," range ) "=" shapes
//! range      = uint ":" uint                    ; start < end
//! uint       = "0" / ( %x31-39 *DIGIT )         ; fits a signed 64-bit integer
//! digest     = 64( DIGIT / %x61-66 )            ; a work-key digest, lowercase hex
//! shapes     = shape *( "," shape )
//! shape      = 1*( %x61-7A / DIGIT / "_" / "-" )
//! selections = JSON object, at least one member, each key a digest and each
//!              value a DerivationCoverage
//! ```
//!
//! A `whole` clause cites a whole-source qualification under the base policy;
//! a `scoped` clause cites a chunk qualification (`qualification-scope-v1`).
//! The legacy v1 prefix is the same value with whole clauses only: v1 is a
//! strict subset of v2 with the same meaning, so a stored v1 reason reads as
//! current and is never re-derived. This code never writes v1.
//!
//! The parse runs on bytes. Every separator is ASCII, and U+037E GREEK QUESTION
//! MARK (canonically equivalent to `;`) is neither a separator nor a shape byte,
//! so a clause holding it is refused. Any other prefix, an unknown version
//! included, is refused.

mod clauses;
mod exclusion_clause;
mod exclusions_v1;
mod exclusions_v2;
mod format_exclusions;
mod format_routing;
mod parse;
mod qualified_reason;
mod routing_v3;
mod uint;

pub(crate) use exclusion_clause::ExclusionClause;
pub(crate) use exclusions_v1::EXCLUSIONS_V1;
pub(crate) use exclusions_v2::EXCLUSIONS_V2;
pub(crate) use format_exclusions::format_exclusions;
pub(crate) use format_routing::format_routing;
pub(crate) use parse::parse;
pub(crate) use qualified_reason::QualifiedReason;
pub(crate) use routing_v3::ROUTING_V3;
pub(crate) use uint::uint;

#[cfg(test)]
mod exclusion_reason_tests;
