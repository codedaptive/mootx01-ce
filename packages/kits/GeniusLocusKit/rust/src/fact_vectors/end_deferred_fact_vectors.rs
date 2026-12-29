//! `end_deferred_fact_vectors`: closes a deferral of inline fact vectors.

use crate::coordinator::{EstateCoordinator, EstateMountState, GeniusLocusKitError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    /// Close a deferral. A handle not in the registry returns `EstateNotOpen` first, whatever
    /// deferral depth it holds. The outermost close pays every fact owed its vectors, a page of
    /// `encoder_batch` facts per encoder call (`encode_owed_fact_vector_page`, the fact-vector
    /// duty's own path), so the facts the deferral filed leave it vectored, bit 14 set, as inline
    /// filing left them. With no encoder or vector store registered nothing is paid, as inline
    /// filing paid nothing. A lane-fatal encode error turns the lane off and ends the pages
    /// (`encode_owed_fact_vector_page`); the facts not paid stay owed. An outermost
    /// close on a quiesced or draining estate closes the deferral and pays nothing, leaving the
    /// facts owed. Returns the facts encoded.
    pub fn end_deferred_fact_vectors(&self, handle: &EstateHandle, now: i64) -> Result<usize, GeniusLocusKitError> {
        self.estate_for(handle)?;
        {
            let mut depths = self.deferred_fact_vectors.borrow_mut();
            let Some(depth) = depths.get_mut(handle) else { return Ok(0) };
            *depth = depth.saturating_sub(1);
            if *depth > 0 { return Ok(0); }
            depths.remove(handle);
        }
        if matches!(self.mount_state(handle), Some(EstateMountState::Quiesced | EstateMountState::Draining)) {
            return Ok(0);
        }
        let mut encoded = 0usize;
        let mut cursor: Option<String> = None;
        loop {
            let page = self.encode_owed_fact_vector_page(handle, cursor.as_deref(), now)?;
            encoded += page.encoded;
            match page.next_cursor {
                Some(next) => cursor = Some(next),
                None => break,
            }
        }
        Ok(encoded)
    }
}
