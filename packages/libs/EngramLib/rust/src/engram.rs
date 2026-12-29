use substrate_types::fingerprint256::Fingerprint256;

/// 256-bit engram: the substrate's `Fingerprint256` (four 64-bit blocks)
/// under this name. The alias adds no wrapper: `Engram::new(b0, b1, b2, b3)`
/// and `Engram::ZERO` are the substrate's constructors, and the block
/// fields are public on the substrate type. `wire_bytes` and
/// `from_wire_bytes` (32 bytes, block 0 first, each block little-endian)
/// are the substrate's too; `from_wire_bytes` fails with
/// `engram_lib::WireError`.
pub type Engram = Fingerprint256;
