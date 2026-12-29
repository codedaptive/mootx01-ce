use substrate_kernel::sha256;
use crate::verbs::{LatticeAnchor, RowId};
use substrate_types::hlc::HLC;

/// Deterministic event identity: SHA-256 over a stable wire encoding,
/// first 16 bytes folded to u128. Byte order is a wire contract, pinned by
/// the shared vector in audit_gate_tests.rs: estate(16 BE) ++ row(16 BE) ++
/// hlc.wire_bytes(16) ++ verb utf8 ++ 0 ++ after.{0,1,2} u64 BE ++ udc u64 BE ++ qid u64 BE.
pub fn content_id(
    estate_uuid: u128, row_id: RowId, hlc: &HLC, verb: &str,
    after: (i64, i64, i64), after_anchor: LatticeAnchor,
) -> u128 {
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(&estate_uuid.to_be_bytes());     // 16
    bytes.extend_from_slice(&row_id.0.to_be_bytes());        // 16
    bytes.extend_from_slice(&hlc.wire_bytes());              // 16
    bytes.extend_from_slice(verb.as_bytes());
    bytes.push(0);
    bytes.extend_from_slice(&(after.0 as u64).to_be_bytes());
    bytes.extend_from_slice(&(after.1 as u64).to_be_bytes());
    bytes.extend_from_slice(&(after.2 as u64).to_be_bytes());
    bytes.extend_from_slice(&after_anchor.udc_code.to_be_bytes());
    bytes.extend_from_slice(&after_anchor.qid_pointer.to_be_bytes());
    let h = sha256::hash(&bytes);
    let mut id = [0u8; 16];
    id.copy_from_slice(&h[0..16]);
    u128::from_be_bytes(id)
}
