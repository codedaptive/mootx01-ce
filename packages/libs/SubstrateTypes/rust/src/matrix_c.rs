// Correlation matrix C per cookbook § 6.2.

mod matrix_c;
mod matrix_c_impl;
mod default_for_matrix_c;

pub use matrix_c::MatrixC;

#[cfg(test)]
use crate::matrix_f::MatrixF;
#[cfg(test)]
use crate::matrix_wire_error::MatrixWireError;

#[cfg(test)]
mod tests;
