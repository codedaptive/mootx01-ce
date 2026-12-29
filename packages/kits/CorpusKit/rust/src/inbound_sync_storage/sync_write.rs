/// Which sync-tagged write an inbound row arrived on.
#[derive(Clone, Copy)]
pub(super) enum SyncWrite<'a> {
    Insert,
    /// The caller's conflict columns. Used only on a forwarded table: a `chunks` or
    /// `corpus_erasures` write conflicts on `id` (SPEC § 13.4).
    Upsert(&'a [String]),
}
