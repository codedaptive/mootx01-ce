use substrate_kernel::float_vec_ops::l2_norm;

const NORM_TOLERANCE: f32 = 0.005;

pub(crate) fn assert_norm_within_reference(label: &str, actual: &[f32], reference: &[f32]) {
    let (actual_norm, reference_norm) = (l2_norm(actual), l2_norm(reference));
    assert!(
        (actual_norm - reference_norm).abs() <= NORM_TOLERANCE * reference_norm,
        "{label}: norm {actual_norm:.6} is not within {:.1}% of the reference norm {reference_norm:.6}",
        NORM_TOLERANCE * 100.0
    );
}
