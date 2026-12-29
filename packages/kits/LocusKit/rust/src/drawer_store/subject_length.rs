use unicode_segmentation::UnicodeSegmentation;

/// Returns the grapheme-cluster count of `subject`.
///
/// The unit is the grapheme cluster, so both ports agree on the count for the
/// same input (contract B-18). Use this function at every site that enforces or
/// reports the `SUBJECT_LENGTH_CONTRACT`: `.chars().count()` counts Unicode
/// scalars and gives a different count on subjects that contain combining
/// characters.
pub fn subject_length(subject: &str) -> usize {
    UnicodeSegmentation::graphemes(subject, true).count()
}
