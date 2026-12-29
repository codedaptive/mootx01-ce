// svd/jacobi_svd_cancelled.rs
//
// `JacobiSvdCancelled`: the error of a cancelled decomposition.

/// Cooperative cancellation discards partial decomposition factors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JacobiSvdCancelled;
