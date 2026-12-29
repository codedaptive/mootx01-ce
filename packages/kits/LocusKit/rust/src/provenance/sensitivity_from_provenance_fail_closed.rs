use substrate_kernel::bit_field;

use super::Sensitivity;

impl Sensitivity {
    /// Fail-closed decode of the sensitivity field read from a whole
    /// provenance word: bits 30-35, the same field `Drawer::sensitivity`
    /// reads. Declared raws (0, 16, 32, 48) decode to themselves and any other
    /// raw to `Secret`, via `from_raw_fail_closed`. The bit layout lives in
    /// LocusKit, so callers pass the word, not the field. It decodes only:
    /// callers decide admission from the decoded tier. `from_raw` is the
    /// neutral decode. Swift twin: `Sensitivity.failClosed(provenance:)`.
    pub fn from_provenance_fail_closed(provenance: i64) -> Sensitivity {
        Sensitivity::from_raw_fail_closed(bit_field::extract_field(provenance, 30, 6))
    }
}
