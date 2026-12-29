/// Block 0 input: concatenation of the three Int64 bitmap columns
/// (192 bits total). Result is three u64 words in
/// adjective-operational-provenance order.
pub fn bitmap_input(adjective: u64, operational: u64, provenance: u64) -> Vec<u64> {
    vec![adjective, operational, provenance]
}
