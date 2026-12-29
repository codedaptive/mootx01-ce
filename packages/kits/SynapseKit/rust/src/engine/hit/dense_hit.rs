//! `DenseHit`: one dense lane hit and its distance codec. Its order is in
//! `dense_hit_ord.rs` and `dense_hit_partial_ord.rs`.

use super::*;

/// Result carrier for a single dense lane hit.
///
/// `raw_distance` is one `i32` for every lane so downstream fusion sees a
/// uniform type, and integer order on it is distance order:
/// - binary Hamming: the popcount (0–256);
/// - float lanes (cosine, L2, dot) and Jaccard: the f32 distance in
///   order-preserving integer form (`encode_float_distance`), which is
///   lossless, so `float_distance()` / `jaccard_distance()` return the exact
///   f32 the engine ranked by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DenseHit {
    pub key: VectorRecordKey,
    /// Raw per-lane distance. Binary Hamming: the popcount (0–256). Float
    /// lanes and Jaccard: `encode_float_distance(distance)`.
    pub raw_distance: i32,
    pub metric: DenseMetric,
}

impl DenseHit {
    /// Encode an f32 distance as an `i32` whose integer order equals the
    /// float order (SPEC B-13f), so `raw_distance` sorts correctly for
    /// signed distances such as the negated dot product.
    ///
    /// The f32 bit pattern read as `i32` is already ordered for non-negative
    /// values (sign bit clear, larger magnitude = larger bits). A negative
    /// value has the sign bit set, so it reads as a negative `i32`, but its
    /// magnitude bits run the wrong way; flipping the 31 non-sign bits
    /// (`^ 0x7FFF_FFFF`) reverses them, which puts more-negative floats at
    /// smaller integers while keeping every negative below every
    /// non-negative. -0.0 encodes as +0.0 (0) so the two zeros, equal as
    /// floats, are equal as integers. The mapping is a bijection on all
    /// other bit patterns, so `decode_float_distance` recovers the value
    /// exactly. The Swift port's `DenseHit.encodeFloatDistance` is the same
    /// function.
    pub fn encode_float_distance(distance: f32) -> i32 {
        let bits = distance.to_bits() as i32;
        if bits == i32::MIN {
            // -0.0: the sign bit alone.
            0
        } else if bits < 0 {
            bits ^ 0x7FFF_FFFF
        } else {
            bits
        }
    }

    /// Invert `encode_float_distance`. The non-sign-bit flip is its own
    /// inverse and leaves the sign bit set, so a negative raw value decodes
    /// with the same XOR.
    pub fn decode_float_distance(raw: i32) -> f32 {
        let bits = if raw < 0 { raw ^ 0x7FFF_FFFF } else { raw };
        f32::from_bits(bits as u32)
    }

    /// Construct a Jaccard hit: stores the [0,1] Jaccard DISTANCE through
    /// `encode_float_distance`, the float-lane encoding.
    pub fn jaccard(key: VectorRecordKey, distance: f64) -> Self {
        Self {
            key,
            raw_distance: Self::encode_float_distance(distance as f32),
            metric: DenseMetric::JACCARD,
        }
    }

    /// The Jaccard distance for `Binary(Jaccard)` hits, decoded from
    /// `raw_distance`.
    pub fn jaccard_distance(&self) -> Option<f64> {
        if self.metric == DenseMetric::JACCARD {
            Some(f64::from(Self::decode_float_distance(self.raw_distance)))
        } else {
            None
        }
    }

    /// The Hamming distance for Binary metrics. Returns `None` if
    /// the metric is not binary.
    pub fn hamming_distance(&self) -> Option<u32> {
        if self.metric.is_binary() {
            Some(self.raw_distance as u32)
        } else {
            None
        }
    }

    /// The float distance for Float metrics, decoded exactly from
    /// `raw_distance`. Returns `None` if the metric is not float.
    pub fn float_distance(&self) -> Option<f32> {
        if self.metric.is_float() {
            Some(Self::decode_float_distance(self.raw_distance))
        } else {
            None
        }
    }
}
