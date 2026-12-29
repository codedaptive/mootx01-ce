//! Wire parity gate: cases where the Rust port's wire output must match Swift.
//!
//! A1 — sensitivity_ceiling() must default to Elevated.
//! A2 — depth:full emits a tunnels key, as [] when no tunnels are linked.
//! A3 — TunnelKind wire strings must be camelCase.
//! A4 — refused_sibling_memory_ids must appear in erase JSON.
//! Also: skim reference-expansion limits, lens dense fields, restricted rows and
//! the provenance gate, and the proposed tunnel lifecycle.
//!
//! Every test drives the full v2 route:
//!   Dispatcher::handle → surface::execute → lower
//!
//! The tests live in `aria_v2_wire_parity_tests/`, one file per behaviour; the
//! shared helpers are in `aria_v2_wire_parity_tests/support.rs`.

mod support;
mod sensitivity_ceiling;
mod memory_get_depth;
mod skim_reference_limits;
mod tunnel_kind_wire_strings;
mod erase_refused_siblings;
mod lens_dense_fields;
mod lens_restricted_rows;
mod lens_provenance_gate;
mod proposed_tunnel_lifecycle;
