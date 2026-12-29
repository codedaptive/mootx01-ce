/// The prefix of the `LocusKitError::InvalidContent` text a fact refresh
/// carries when the audit gate refuses it: `"<this>: <gate violation>"`, the
/// violation's `Display`. Public so GeniusLocusKit can tell that refusal from
/// the refresh path's other `InvalidContent` cases by prefix. The string is
/// identical to Swift `DrawerStore.factRefreshGateRefusal`.
pub const FACT_REFRESH_GATE_REFUSAL: &str = "fact refresh rejected by audit gate";
