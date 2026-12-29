// sha256.rs
//
// SHA-256 content-hash primitive for the substrate (cookbook §1.4, I-25: one
// implementation per atomic).
//
// Per the centralization rule (cookbook F18): content addressing is a math
// atomic and lives in SubstrateKernel (this crate). SubstrateLib consumes it
// for its AuditGate. The audit-log content ID (cookbook §5.1: entries are
// content-addressed by SHA-256 over their wire encoding) hashes through this
// one implementation, as do the Merkle hashes and keyed commitments in
// SubstrateLib, so every kit that content-addresses an audit entry produces
// identical IDs and the G-Set deduplicates correctly across replicas and tiers.
//
// Faithful, dependency-free FIPS 180-4 SHA-256. The NIST published vectors and
// the padding-boundary digests are checked in sha256/tests.rs. The RFC 6234
// vectors and the audit content-ID preimage vector are checked in
// rust/tests/sha256_vectors.rs. A change to this output changes every audit
// content ID built on it, so those vectors are the tripwire.

mod hash;
mod secure_zero;
pub use hash::hash;
pub(crate) use secure_zero::secure_zero;

#[cfg(test)]
mod tests;
