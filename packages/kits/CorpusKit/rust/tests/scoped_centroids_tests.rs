// codechi:test zit
use std::collections::HashMap;

use corpus_kit::scoped_centroids::ContainerCentroidFold;

/// SPEC container centroid fold; twin ContainerCentroidFoldTests.centroidFoldWeightsSpansAndEnforcesDistinctSourceFloor.
#[test]
fn centroid_fold_weights_spans_and_enforces_distinct_source_floor() {
    let sources = HashMap::from([
        ("a".to_string(), vec![vec![1.0, 0.0], vec![3.0, 0.0]]),
        ("b".to_string(), vec![vec![0.0, 2.0]]),
        ("c".to_string(), vec![vec![0.0, 4.0]]),
    ]);
    let room = ContainerCentroidFold::from_sources("room", "model", 7, &sources).unwrap();
    assert_eq!((room.distinct_source_count, room.span_count), (3, 4));
    assert_eq!(room.sum, vec![4.0, 6.0]);
    assert!(room.publishable());

    let other_sources = HashMap::from([
        ("d".to_string(), vec![vec![10.0, 0.0]; 3]),
        ("e".to_string(), vec![vec![0.0, 10.0]; 3]),
    ]);
    let other = ContainerCentroidFold::from_sources("other", "model", 7, &other_sources).unwrap();
    assert_eq!((other.distinct_source_count, other.span_count), (2, 6));
    assert!(!other.publishable());
    let parent = ContainerCentroidFold::parent("wing", &[room.clone(), other.clone()]).unwrap().unwrap();
    assert_eq!((parent.distinct_source_count, parent.span_count), (5, 10));
    assert_eq!(parent.sum, vec![34.0, 36.0]);
    assert_eq!(parent.mean(), vec![3.4, 3.6]);
    let equal_child_mean: Vec<_> = room.mean().iter().zip(other.mean()).map(|(a, b)| (a + b) / 2.0).collect();
    assert_ne!(parent.mean(), equal_child_mean);
}

/// SPEC I-7; twin CorpusContentBoundaryTests.digestByteOverloadsMatchStringForEmptyAndLongInputs.
#[test]
fn content_digest_bytes_matches_string_and_long_sha256_vector() {
    use corpus_kit::content::{content_digest, content_digest_bytes};
    let long = "a".repeat(10_000);
    for (input, expected) in [
        ("", "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
        ("abc", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
        (long.as_str(), "27dd1f61b867b6a0f6e9d8a41c43231de52107e53ae424de8f847b821db4b711"),
    ] {
        assert_eq!(content_digest(input), expected);
        assert_eq!(content_digest_bytes(input.as_bytes()), expected);
        assert_eq!(content_digest_bytes(input.as_bytes()), content_digest(input));
    }
}
