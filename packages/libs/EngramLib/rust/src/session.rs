use substrate_kernel::kernel::SubstrateKernel;

#[path = "session_impl.rs"]
mod session_impl;
#[path = "session_default.rs"]
mod session_default;

/// A long-lived session holding one kernel instance. Covers `distance`,
/// `distances`, `find_nearest`, `find_within`, and set `union`; the
/// single-nearest, pair-union, and Jaccard functions exist only on
/// `EngramLib`.
pub struct Session {
    k: Box<dyn SubstrateKernel>,
}
