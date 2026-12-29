// nmf/nmf_factorization.rs
//
// `NMFFactorization`.

#[derive(Debug, Clone)]
pub struct NMFFactorization {
    pub w: Vec<Vec<f32>>,    // m × k
    pub h: Vec<Vec<f32>>,    // k × n
    pub rank: usize,
    pub iterations: usize,
    pub final_error: f32,
}
