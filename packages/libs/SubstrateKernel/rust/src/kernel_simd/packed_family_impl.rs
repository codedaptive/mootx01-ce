// Inherent impl of `PackedFamily`: packing a family's 64 planes.

use super::*;
use super::packed_family::PackedFamily;

impl PackedFamily {
    /// Packs the 64 planes of `family` into the SoA layout. The word count
    /// is plane 0's positive-mask length. Every plane's positive and
    /// negative mask must have that length. The check runs over all planes
    /// before the packing loop indexes any of them. A mismatch panics with
    /// a message naming the plane, the mask and both lengths. Like
    /// `Hyperplane::sign`, which panics on a length mismatch instead of
    /// returning an error, a malformed family is rejected by panic.
    pub(super) fn new(family: &HyperplaneFamily) -> Self {
        assert_eq!(family.planes.len(), 64,
                   "PackedFamily requires exactly 64 planes");
        let wc = family.planes[0].positive_mask.len();
        for (i, plane) in family.planes.iter().enumerate() {
            if plane.positive_mask.len() != wc {
                panic!("PackedFamily: plane {} positive_mask has {} words, expected {}",
                       i, plane.positive_mask.len(), wc);
            }
            if plane.negative_mask.len() != wc {
                panic!("PackedFamily: plane {} negative_mask has {} words, expected {}",
                       i, plane.negative_mask.len(), wc);
            }
        }
        let mut pos = Vec::with_capacity(16 * wc);
        let mut neg = Vec::with_capacity(16 * wc);
        for g in 0..16 {
            let p0 = &family.planes[4 * g + 0];
            let p1 = &family.planes[4 * g + 1];
            let p2 = &family.planes[4 * g + 2];
            let p3 = &family.planes[4 * g + 3];
            for i in 0..wc {
                pos.push(u64x4::from_array([
                    p0.positive_mask[i],
                    p1.positive_mask[i],
                    p2.positive_mask[i],
                    p3.positive_mask[i],
                ]));
                neg.push(u64x4::from_array([
                    p0.negative_mask[i],
                    p1.negative_mask[i],
                    p2.negative_mask[i],
                    p3.negative_mask[i],
                ]));
            }
        }
        PackedFamily { positive: pos, negative: neg, word_count: wc }
    }
}
