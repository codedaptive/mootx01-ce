// Co-occurrence matrix O per cookbook § 6.3.

mod cooccurrence_key;
mod cooccurrence_key_impl;
mod matrix_o;
mod matrix_o_impl;

pub use cooccurrence_key::CooccurrenceKey;
pub use matrix_o::MatrixO;

#[cfg(test)]
use crate::matrix_wire_error::MatrixWireError;

#[cfg(test)]
mod tests;
