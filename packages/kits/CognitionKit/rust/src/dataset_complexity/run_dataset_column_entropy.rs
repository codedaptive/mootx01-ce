//! The dataset column-entropy entry point and its counting helpers.

use std::collections::HashMap;

use neuron_kit::complexity;

use super::ColumnEntropyOutput;

/// Compute Shannon entropy of a column's value distribution, and optionally
/// mutual information between two columns.
///
/// - `column_a`: String values for the first column. `None` entries are nulls.
/// - `column_b`: Optional second column; when `Some`, mutual information
///   between `column_a` and `column_b` is computed over jointly non-null rows.
///
/// Empty (all-null) input yields `entropy_a = 0.0` (B-8).
pub fn run_dataset_column_entropy<'a>(
    column_a: &[Option<&'a str>],
    column_b: Option<&[Option<&'a str>]>,
) -> ColumnEntropyOutput {
    match column_b {
        Some(b) => run_two_column(column_a, b),
        None => run_single_column(column_a),
    }
}

// MARK: - Private helpers

fn run_single_column(column_a: &[Option<&str>]) -> ColumnEntropyOutput {
    let null_count = column_a.iter().filter(|v| v.is_none()).count();
    let non_null: Vec<&str> = column_a.iter().filter_map(|v| *v).collect();
    let (counts, _) = frequency_counts(&non_null);
    let result = complexity(&counts, None, None);
    ColumnEntropyOutput {
        result,
        non_null_count: non_null.len(),
        null_count,
    }
}

fn run_two_column<'a>(column_a: &[Option<&'a str>], column_b: &[Option<&'a str>]) -> ColumnEntropyOutput {
    // Only rows where BOTH columns are non-null contribute.
    let mut pairs_a: Vec<&str> = Vec::new();
    let mut pairs_b: Vec<&str> = Vec::new();
    let mut null_count = 0usize;
    for (av, bv) in column_a.iter().zip(column_b.iter()) {
        match (av, bv) {
            (Some(a), Some(b)) => {
                pairs_a.push(a);
                pairs_b.push(b);
            }
            _ => null_count += 1,
        }
    }
    let (counts_a, keys_a) = frequency_counts(&pairs_a);
    let (counts_b, keys_b) = frequency_counts(&pairs_b);
    let joint = build_joint_matrix(&pairs_a, &pairs_b, &keys_a, &keys_b);
    let result = complexity(&counts_a, Some(&counts_b), Some(&joint));
    ColumnEntropyOutput {
        result,
        non_null_count: pairs_a.len(),
        null_count,
    }
}

/// Build a sorted frequency count array from a string slice.
///
/// Returns `(counts, keys)` where `keys` is sorted alphabetically so bin
/// order is deterministic, as in `complexity_recipe::distribution`.
fn frequency_counts(values: &[&str]) -> (Vec<f32>, Vec<String>) {
    let mut freq: HashMap<String, usize> = HashMap::new();
    for &v in values {
        *freq.entry(v.to_owned()).or_insert(0) += 1;
    }
    let mut keys: Vec<String> = freq.keys().cloned().collect();
    keys.sort();
    let counts = keys.iter().map(|k| freq[k] as f32).collect();
    (counts, keys)
}

/// Build a joint count matrix for mutual information.
///
/// `joint[i][j]` = count of rows where `column_a == keys_a[i]` AND
/// `column_b == keys_b[j]`. Keys are the sorted distinct values from
/// `frequency_counts`.
fn build_joint_matrix(
    pairs_a: &[&str],
    pairs_b: &[&str],
    keys_a: &[String],
    keys_b: &[String],
) -> Vec<Vec<f32>> {
    let idx_a: HashMap<&str, usize> = keys_a.iter().enumerate().map(|(i, k)| (k.as_str(), i)).collect();
    let idx_b: HashMap<&str, usize> = keys_b.iter().enumerate().map(|(i, k)| (k.as_str(), i)).collect();
    let mut matrix = vec![vec![0.0f32; keys_b.len()]; keys_a.len()];
    for (&va, &vb) in pairs_a.iter().zip(pairs_b.iter()) {
        if let (Some(&ia), Some(&ib)) = (idx_a.get(va), idx_b.get(vb)) {
            matrix[ia][ib] += 1.0;
        }
    }
    matrix
}
