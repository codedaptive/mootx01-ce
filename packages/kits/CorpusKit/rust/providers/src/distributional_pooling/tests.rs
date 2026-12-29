// codechi:test zit
use super::*;
use std::collections::HashMap;

fn table() -> HashMap<String, Vec<f32>> {
    let mut m = HashMap::new();
    m.insert("a".to_string(), vec![1.0, 0.0, 0.0]);
    m.insert("b".to_string(), vec![0.0, 1.0, 0.0]);
    m.insert("c".to_string(), vec![0.0, 0.0, 1.0]);
    m
}

fn weights() -> HashMap<String, f32> {
    let mut m = HashMap::new();
    m.insert("a".to_string(), 1.0);
    m.insert("b".to_string(), 0.5);
    m.insert("c".to_string(), 0.0); // a term in every document weighs nothing
    m
}

#[test]
fn pooling_is_a_set_function_of_the_bag() {
    let v = table();
    let w = weights();
    let x = pool(&["a".into(), "b".into(), "a".into()], &v, &w, &[], 3);
    let y = pool(&["b".into(), "a".into()], &v, &w, &[], 3);
    assert_eq!(x, y, "order and repetition must not change the pooled vector");
}

#[test]
fn idf_zero_term_contributes_nothing_but_counts_as_a_hit() {
    let v = table();
    let w = weights();
    let (only_c, hits) = pool(&["c".into()], &v, &w, &[], 3);
    assert_eq!(hits, 1);
    assert!(only_c.is_none(), "an all-zero pooled vector is no signal");
}

#[test]
fn oov_only_is_zero_hits() {
    let (vec, hits) = pool(&["zzz".into()], &table(), &weights(), &[], 3);
    assert_eq!(hits, 0);
    assert!(vec.is_none());
}

#[test]
fn mean_direction_removal_is_a_projection() {
    let unit = vec![0.6f32, 0.8, 0.0];
    let m = vec![1.0f32, 0.0, 0.0];
    let out = remove_mean_direction(&unit, &m);
    assert_eq!(out, vec![0.0, 0.8, 0.0]);
    assert_eq!(remove_mean_direction(&unit, &[]), unit, "no mean → unchanged");
}
