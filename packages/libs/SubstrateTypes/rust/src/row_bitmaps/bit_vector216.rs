/// Dense 216-bit view for field-presence consumers (e.g. MatrixF).
/// Two initializers:
///
/// `from_row_bitmaps` — builds from a live substrate row. Reads each
///   of the 36 fields' 6-bit values via `RowBitmaps::field` and maps
///   each set bit to its absolute position `field * 6 + bit`.
///
/// `from_presence_bytes` — builds from a raw 27-byte (216-bit)
///   presence pattern where bit at absolute index `field * 6 + bit`
///   is packed at `bytes[pos/8]`, bit `pos%8` (LSB-first). This is
///   the canonical layout for the harness vector format (cookbook §6.1).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BitVector216 {
    // 27 bytes = 216 bits, packed LSB-first per absolute position.
    pub(super) storage: [u8; 27],
}
