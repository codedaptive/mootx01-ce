// community_detection/community_detection_canonicalize.rs
//
// Label canonicalization of `CommunityDetection`. Mirrors
// CommunityDetection+Canonicalize.swift.

use std::collections::HashMap;
use super::CommunityDetection;

impl CommunityDetection {
    pub fn canonicalize(labels: &[usize]) -> Vec<usize> {
        let mut renumber: HashMap<usize, usize> = HashMap::new();
        let mut next = 0usize;
        let mut out = Vec::with_capacity(labels.len());
        for &lab in labels {
            if let Some(&r) = renumber.get(&lab) {
                out.push(r);
            } else {
                renumber.insert(lab, next);
                out.push(next);
                next += 1;
            }
        }
        out
    }
}
