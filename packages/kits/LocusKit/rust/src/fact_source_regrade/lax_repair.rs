/// What one run of the lax-fact repair did ([`backfill_lax`](super::backfill_lax)). Counts only: the
/// repair reports no row content.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LaxRepair {
    /// Facts written: raised to the stricter of their floor and their source,
    /// with only their floor recorded, or with their stored whole floor marked
    /// per field when their source is empty or absent.
    pub regraded: usize,
    /// Written facts whose floor was read against their source's access today
    /// because the source's audit trail does not give its access at filing
    /// ([`source_access_at`](super::source_access_at) returned `None`: an empty trail, an access change
    /// with no audit event, an event that does not start where the one before
    /// left off, or a first event with a before-bitmap after the filing) or
    /// the fact has no readable `filedAt`. Each such write's event reason carries
    /// [`FLOOR_READ_TODAY_NOTE`](super::FLOOR_READ_TODAY_NOTE), so these floors can be found later.
    /// Only written facts with a held source are counted, the floors this run
    /// recorded, so a second run, which writes nothing, counts none. Marking a
    /// stored whole floor without a source reads no source and is not counted.
    /// A fact with a held source is left unwritten when neither access nor floor
    /// needs a write; an already recorded, marked floor can still hold it above
    /// the source. An unwritten source-less fact has no unmarked recorded floor.
    pub fell_back: usize,
    /// Written facts whose floor, read against the source at filing, clears a
    /// field the reading against the source today would have floored
    /// (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade). Each such write's event reason carries [`trail_cleared_note`](super::trail_cleared_note),
    /// naming the fields. Never counted with [`LaxRepair::fell_back`]: a floor
    /// read today clears nothing. A source-less mark reads no trail and is not
    /// counted here or in [`LaxRepair::trail_cleared_fields`].
    pub trail_cleared: usize,
    /// The fields those facts' notes name, summed over the facts.
    pub trail_cleared_fields: usize,
}
