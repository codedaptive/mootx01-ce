//! The declared RowState raws of the liveness axis and the one membership
//! test every liveness reader uses.
//!
//! The liveness axis is `adjective_bitmap & 63`, mirrored in the
//! `g_state_cluster` column. Declared raws are 0-3 (Cluster A, currently
//! believed), 16-19 (Cluster B, knew in the past) and 32-33 (Cluster C,
//! terminal; 33 is the tombstone). Every other raw is undeclared.
//!
//! The typed accessor reads an undeclared raw as `.rejected` (32). A raw-side
//! reader and a storage predicate must therefore agree with the accessor:
//! an undeclared raw is treated exactly as raw 32 is. Every reader draws its
//! set from this module, so no site keeps a literal copy of its own.

mod cluster_raws;
mod contains;
mod is_currently_believed;
mod membership;
#[cfg(test)]
mod tests;

pub(crate) use self::cluster_raws::{CURRENTLY_BELIEVED, DECLARED, KNEW_PAST, TERMINAL, UNDECLARED_BELOW_B};
pub(crate) use self::contains::contains;
pub(crate) use self::is_currently_believed::is_currently_believed;
pub(crate) use self::membership::membership;
