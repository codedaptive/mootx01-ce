// fan_out.rs — Lattice-scoped read fan-out across open estates.
//
// The overlap predicate is the conformance-gated unit: every shipping
// implementation across both legs must agree on which open estates
// a query region selects, given identical inputs. Parity tests live
// in `tests/parity.rs`.

mod estate_coordinator_fan_out;
mod estate_recall_contribution;
mod lattice_region;

pub use estate_recall_contribution::EstateRecallContribution;
pub use lattice_region::LatticeRegion;
