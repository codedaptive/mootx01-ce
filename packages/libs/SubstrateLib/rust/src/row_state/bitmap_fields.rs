/// The three bitmap fields whose interactions I-22 governs. Per
/// cookbook § 2.8 (the bitmap-field verification table) and
/// § 9.5 forbidden combinations.
#[derive(Debug, Clone, Copy)]
pub struct BitmapFields {
    pub adjective: u64,
    pub operational: u64,
    pub provenance: u64,
}
