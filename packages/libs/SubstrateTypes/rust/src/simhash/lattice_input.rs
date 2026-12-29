/// Block 1 input (cookbook § 3.3): 64 bits assembled as
///   bits 0..16   UDC code prefix FNV-1a (16 bits)
///   bits 16..32  Q-ID direct FNV-1a (16 bits)
///   bits 32..64  Q-ID subclass closure XOR-FNV (32 bits)
pub fn lattice_input(udc_prefix_hash: u16, qid_direct_hash: u16,
                     qid_closure_hash: u32) -> Vec<u64> {
    let mut w: u64 = 0;
    w |= udc_prefix_hash as u64;
    w |= (qid_direct_hash as u64) << 16;
    w |= (qid_closure_hash as u64) << 32;
    vec![w]
}
