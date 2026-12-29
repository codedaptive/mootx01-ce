//! `normalized_fdc_code`: an FDC code with blank mapped to the sentinel.
use super::default_lattice_code::DEFAULT_LATTICE_CODE;

// pub(crate): shared by the v2 lower (`reclassify_fdc` in v2/data_mobility_lower/direct_data_mobility_lower_v2_data_mobility_lower.rs).
// One normalisation rule: empty or whitespace-only code becomes the sentinel.
pub(crate) fn normalized_fdc_code(code: &str) -> String {
    let trimmed = code.trim();
    if trimmed.is_empty() {
        DEFAULT_LATTICE_CODE.to_string()
    } else {
        trimmed.to_string()
    }
}
