// Temporal causality matrix T per cookbook § 6.4.

mod causality_key;
mod causality_key_impl;
mod matrix_t;
mod matrix_t_impl;

pub use causality_key::CausalityKey;
pub use matrix_t::MatrixT;

#[cfg(test)]
use crate::matrix_wire_error::MatrixWireError;

#[cfg(test)]
mod tests;
