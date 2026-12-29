//! Modes dispatch tests and golden-pin coaching fixture test.
//!
//! ## Coverage
//!
//!   A. Unknown mode name: fail-open (no Err, hint appended)
//!   B. Unknown variant: fail-open (no Err, hint appended)
//!   C. ModeDeclaration parser: recognized names, variants, and unknowns
//!   D. Golden-pin: PeriodicCoach::render_block produces byte-identical output
//!      for the shared fixture snapshot
//!   E. Coaching cadence: should_coach fires at multiples of coaching_calls_x
//!   F. Sticky Recall=Auto sets answer override for moot_memory_search
//!   G. mode: arg appears in every tool's inputSchema
//!
//!   H. Dispatcher wire-text: exactly one "hint:" for unknown mode (double-prefix gate)
//!   I. Sticky recall e2e: Recall=Auto on call 1 → moot_memory_search call 2 inherits auto
//!
//!   P. Provisioned modes config dispatched from the estate's modes_config setting:
//!      sticky_enabled=false → declaration accepted, no sticky state stored.
//!      coaching_calls=0 → should_coach never fires across 30 calls.
//!      coaching_calls=2 → should_coach fires at call 2 but not call 1
//!          (discriminating: fails if the default 25 is used instead).
//!
//! The tests live in `modes_tests/`; `support.rs` holds the `tools/call`
//! helper and the reply text reader.

mod support;
mod mode_declaration;
mod golden_pin;
mod coaching_cadence;
mod sticky_state;
mod global_modifier;
mod dispatcher_wire;
mod status_section;
mod provisioned_config;
