use std::collections::BTreeSet;

/// What a package shipped with: `ship_record.json`'s `lab_figures`, and from
/// `run_b_scores.jsonl` its row ids and the rows of each kind whose
/// `package_p` is within 0.01 of the lab cut, the rows a package holding the
/// 0.01 reference bar can flip.
pub struct LabRecord {
    pub true_passed: usize,
    pub false_passed: usize,
    pub cut: f64,
    pub near_true: usize,
    pub near_false: usize,
    pub row_ids: BTreeSet<String>,
}
