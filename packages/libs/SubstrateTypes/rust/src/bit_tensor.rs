// 3D bit-sliced tensor per cookbook § 4.1.
//
// Three axes: row (up to N_rows), field (36 across the bitmap
// columns), bit (6 per field — the I-15 field-width floor). Storage
// is six flat byte buffers, one per bit position. Each scan tests one
// row at a time inside each of the six bit-slice passes (O(N_rows) bit
// tests); it does not process 64 rows per machine word.

mod three_d_bit_tensor;
mod three_d_bit_tensor_impl;

pub use three_d_bit_tensor::ThreeDBitTensor;

#[cfg(test)]
mod tests;
