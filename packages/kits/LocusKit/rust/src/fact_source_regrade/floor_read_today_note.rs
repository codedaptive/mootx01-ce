/// Appended to the reason of a repair event ([`backfill_lax`](super::backfill_lax)) whose floor was
/// read against the source today, because the source's audit trail does not
/// give its access at filing ([`source_access_at`](super::source_access_at) returned `None`) or the
/// fact's `filedAt` does not read ([`LaxRepair::fell_back`](super::LaxRepair::fell_back)). Such a floor
/// carries bit 36 like any other; this note marks it so such floors can be
/// found later (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade).
pub const FLOOR_READ_TODAY_NOTE: &str = "; floor read against the source today: the source's audit trail does not give its access at filing";
