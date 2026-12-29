// topology_projection/hash_direction.rs
//
// The `hash_direction` function.

use super::Point;
use super::fnv1a::fnv1a;

pub(super) fn hash_direction(value: &str) -> Point {
    fn mixed(input: u64) -> u64 {
        let mut z = input.wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    let base = fnv1a(value);
    let unit = |salt: u64| {
        ((mixed(base ^ salt) >> 11) as f64 / 9_007_199_254_740_991.0) * 2.0 - 1.0
    };
    let (mut x, mut y, mut z) = (
        unit(0x243f_6a88_85a3_08d3),
        unit(0x1319_8a2e_0370_7344),
        unit(0xa409_3822_299f_31d0),
    );
    let length = (x * x + y * y + z * z).sqrt();
    if length < 0.000_001 {
        x = 1.0;
        y = 0.0;
        z = 0.0;
    } else {
        x /= length;
        y /= length;
        z /= length;
    }
    Point {
        x: x * 0.98,
        y: y * 0.76,
        z: z * 0.80,
    }
}
