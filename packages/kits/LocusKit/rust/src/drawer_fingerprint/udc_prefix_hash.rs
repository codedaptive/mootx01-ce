/// The UDC prefix hash: FNV-1a (16 bits) of the first four digits of
/// the UDC code, with non-digit separators stripped. "613.71" keys on
/// "6137".
pub fn udc_prefix_hash(udc_code: &str) -> u16 {
    let digits: String = udc_code
        .chars()
        .filter(|c| c.is_ascii_digit())
        .take(4)
        .collect();
    substrate_types::fnv::hash16(&digits)
}
