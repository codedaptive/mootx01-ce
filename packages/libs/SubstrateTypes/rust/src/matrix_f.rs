// Field-presence matrix F per cookbook § 6.1.

mod matrix_f;
mod matrix_f_impl;
mod default_for_matrix_f;

pub use matrix_f::MatrixF;

// Properties
//
//   linearity:   apply_row(delta=k, p) followed by apply_row(delta=-k, p)
//                restores the original matrix (modulo wrap; we use
//                wrapping_add which is overflow-safe).
//   monotone-on-capture: with only delta=+1, every cell is non-negative.
//   reset-idempotent: reset() applied twice equals reset() applied once.

#[cfg(test)]
use crate::matrix_wire_error::MatrixWireError;

#[cfg(test)]
mod tests;
