// Block-selection masks. Bit `n` set ⇒ include block `n` in the
// distance computation.
/// Include block 0 (Bitmap-LSH).
pub const BLOCK_0: u8 = 0b0001;
/// Include block 1 (Lattice-LSH).
pub const BLOCK_1: u8 = 0b0010;
/// Include block 2 (Lineage+Temporal).
pub const BLOCK_2: u8 = 0b0100;
/// Include block 3 (Channel+Source).
pub const BLOCK_3: u8 = 0b1000;
/// Include all four blocks (full 256-bit distance).
pub const ALL_BLOCKS: u8 = 0b1111;
