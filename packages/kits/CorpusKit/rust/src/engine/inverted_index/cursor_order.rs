// cursor_order.rs: the cursor order the WAND and Block-Max WAND loops keep, shared by both.

use super::posting_cursor::PostingCursor;
use super::InvertedIndex;

impl InvertedIndex {
    // MARK: — Shared helpers

    // MARK: — Cursor order

    /// Whether cursor `a` orders before cursor `b`: current_ordinal ascending, then
    /// term_id ascending. Both must be live.
    fn orders_before(a: &PostingCursor<'_>, b: &PostingCursor<'_>) -> bool {
        (a.current_ordinal(), a.term_id) < (b.current_ordinal(), b.term_id)
    }

    /// Drop exhausted cursors and put the rest in (current_ordinal, term_id) order
    /// (a stable sort). Run once per query; the loops then keep the order with
    /// `reinsert`.
    pub(super) fn order_cursors(cursors: &mut Vec<PostingCursor<'_>>) {
        cursors.retain(|c| !c.is_exhausted());
        cursors.sort_by(|a, b| (a.current_ordinal(), a.term_id).cmp(&(b.current_ordinal(), b.term_id)));
    }

    /// Place the cursor at `i` among the cursors after it, which must be
    /// ordered: it is dropped if exhausted, otherwise rotated into that suffix
    /// at the `partition_point`, BEFORE any cursor with an equal key, so equal
    /// keys keep their existing relative order (what a stable re-sort gives).
    /// After a single cursor moves forward this restores the whole order: the
    /// cursors before it order at or before its old key, so it only moves later.
    pub(super) fn reinsert(cursors: &mut Vec<PostingCursor<'_>>, i: usize) {
        if cursors[i].is_exhausted() {
            cursors.remove(i);
            return;
        }
        let landing = {
            let (head, tail) = cursors.split_at(i + 1);
            let moved = &head[i];
            i + 1 + tail.partition_point(|c| Self::orders_before(c, moved))
        };
        cursors[i..landing].rotate_left(1);
    }

    /// Restore the order after cursors in `0..count` moved forward and every
    /// cursor from `count` on did not. Re-inserting from the back keeps the
    /// suffix ordered at each step, so the whole array ends ordered.
    pub(super) fn reorder_prefix(cursors: &mut Vec<PostingCursor<'_>>, count: usize) {
        for i in (0..count).rev() {
            Self::reinsert(cursors, i);
        }
    }
}
