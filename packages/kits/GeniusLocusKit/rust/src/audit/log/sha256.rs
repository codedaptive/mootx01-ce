// audit/log/sha256.rs — the content-hash facade over the substrate SHA-256.
// Content-hash facade for audit entries. The SHA-256 is the canonical
// `substrate_kernel::sha256` (FIPS 180-4, NIST-vector gated); this function keeps
// its name for call sites and the audit_parity re-export.
pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    substrate_kernel::sha256::hash(bytes)
}
