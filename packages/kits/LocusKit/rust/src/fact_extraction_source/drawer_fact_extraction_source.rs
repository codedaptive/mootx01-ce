use super::*;

impl Drawer {
    /// True when this drawer owes, or may publish, fact extraction: not
    /// tombstoned, and currently believed or superseded. The row form of
    /// [`fact_extraction_source_predicate`].
    pub fn is_fact_extraction_source(&self) -> bool {
        // Cookbook §2.3: state is the low 6 bits of adjective_bitmap.
        let raw = self.adjective_bitmap & 63;
        self.tombstoned_at.is_none()
            && (declared_state_raws::is_currently_believed(raw)
                || raw == State::Superseded.raw_value())
    }
}
