//! `BruteForceIndex`: the array it serves, its own or a followed store cell.

use super::*;

impl BruteForceIndex {
    /// The current resident array: the followed store cell's (read-locked
    /// while the view is held) or the index's own.
    pub fn array(&self) -> ArrayView<'_> {
        match &self.followed {
            Some(cell) => ArrayView::Shared(cell.read()),
            None => ArrayView::Own(&self.array),
        }
    }

    /// Serve searches from `cell`, the resident array a `ResidentArrayStore`
    /// owns, instead of from a copy of it.
    ///
    /// The index drops its own array, so the store's buffers have one holder
    /// and its appends grow them in place; a search read-locks the cell for
    /// its duration, so it scans one consistent array while appends wait
    /// their turn (`ResidentCell`). The content served is the store's current
    /// array at every call.
    pub fn follow(&mut self, cell: &ResidentCell) {
        if self.followed.as_ref().is_some_and(|c| c.same_cell(cell)) {
            return;
        }
        self.followed = Some(cell.clone());
        self.array = ResidentVectorArray::empty(VectorKind::Binary, 32);
        self.live_slots_by_item = None;
    }

    /// Stop following and take a private copy of the followed array, for the
    /// mutations (`add`, `remove`) that edit the index's own array.
    pub(super) fn detach(&mut self) {
        if let Some(cell) = self.followed.take() {
            self.array = cell.read().clone();
            self.live_slots_by_item = None;
        }
    }

    /// Make `array` the scan target. For brute force "building" is holding
    /// the array; a caller that already holds the merged array (the resident
    /// array store after a deferred window) hands it over instead of
    /// re-adding every record.
    pub fn replace_array(&mut self, array: ResidentVectorArray) {
        self.followed = None;
        self.array = array;
        self.live_slots_by_item = None;
    }
}
