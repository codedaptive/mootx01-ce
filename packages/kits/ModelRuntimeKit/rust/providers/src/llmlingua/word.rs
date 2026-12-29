use super::*;

#[derive(Debug)]
pub(super) struct Word { pub(super) span:EvidenceSpan, pub(super) text:String, pub(super) probabilities:Vec<f64>, pub(super) chunk:usize }
