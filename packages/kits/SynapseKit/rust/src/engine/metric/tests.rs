// codechi:test zit
//! Unit tests of the metric enums.

use super::*;

#[test]
fn is_binary_and_is_float_are_mutually_exclusive() {
    assert!(DenseMetric::HAMMING.is_binary());
    assert!(!DenseMetric::HAMMING.is_float());
    assert!(DenseMetric::COSINE.is_float());
    assert!(!DenseMetric::COSINE.is_binary());
}

#[test]
fn convenience_constants_have_expected_variants() {
    assert_eq!(DenseMetric::HAMMING, DenseMetric::Binary(BinaryMetric::Hamming));
    assert_eq!(DenseMetric::JACCARD, DenseMetric::Binary(BinaryMetric::Jaccard));
    assert_eq!(DenseMetric::COSINE, DenseMetric::Float(FloatMetric::Cosine));
    assert_eq!(DenseMetric::L2, DenseMetric::Float(FloatMetric::L2));
    assert_eq!(DenseMetric::DOT, DenseMetric::Float(FloatMetric::Dot));
}
