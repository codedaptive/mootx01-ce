//! `should_repair_fdc_anchor`: the reclassification candidate predicate.
use super::default_lattice_code::DEFAULT_LATTICE_CODE;
use super::fdc_reclassify_mode::FdcReclassifyMode;

// pub(crate): shared candidate-selection predicate. The v2 lower calls this
// with the same FdcReclassifyMode it converted from V2FdcReclassifyMode.
pub(crate) fn should_repair_fdc_anchor(
    mode: FdcReclassifyMode,
    old_code: &str,
    old_qid: Option<&str>,
    new_code: &str,
    new_qid: Option<&str>,
) -> bool {
    match mode {
        FdcReclassifyMode::All => true,
        FdcReclassifyMode::SuspectOnly => {
            new_code == DEFAULT_LATTICE_CODE
                || old_code == DEFAULT_LATTICE_CODE
                || (old_code == new_code && old_qid != new_qid)
        }
    }
}
