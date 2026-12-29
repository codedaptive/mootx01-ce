// codechi:test zut
//! Tests of `ri_index_vector`.
use super::super::*;

#[test]
fn index_vector_is_deterministic_for_same_term() {
    let a = ri_index_vector("car");
    let b = ri_index_vector("car");
    assert_eq!(a, b, "same term must produce same index vector every call");
}

#[test]
fn index_vector_has_d_dimensions() {
    let v = ri_index_vector("hello");
    assert_eq!(v.len(), RI_DIMENSION);
}

#[test]
fn index_vector_contains_only_ternary_values() {
    let v = ri_index_vector("hello");
    for (i, &x) in v.iter().enumerate() {
        assert!(
            x == 0.0 || x == 1.0 || x == -1.0,
            "position {i} has non-ternary value {x}"
        );
    }
}

#[test]
fn index_vector_nonzeros_at_most_k() {
    for term in &["car", "vehicle", "dog", "engine", "road"] {
        let v = ri_index_vector(term);
        let nonzeros = v.iter().filter(|&&x| x != 0.0).count();
        assert!(nonzeros >= 1, "{term}: must have at least 1 nonzero");
        assert!(
            nonzeros <= RI_NONZEROS,
            "{term}: nonzeros={nonzeros} exceeds K={RI_NONZEROS}"
        );
    }
}

#[test]
fn distinct_terms_produce_distinct_index_vectors() {
    let car = ri_index_vector("car");
    let dog = ri_index_vector("dog");
    assert_ne!(car, dog, "distinct terms must produce distinct index vectors");
}

#[test]
fn lowercasing_is_applied_before_hashing() {
    let lower = ri_index_vector("car");
    let upper = ri_index_vector("CAR");
    let mixed = ri_index_vector("Car");
    assert_eq!(lower, upper, "lowercase and uppercase must hash identically");
    assert_eq!(lower, mixed, "mixed case must hash identically to lowercase");
}
