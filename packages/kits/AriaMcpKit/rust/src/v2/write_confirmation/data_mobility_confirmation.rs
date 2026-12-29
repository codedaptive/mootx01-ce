/// The success replies of the data-mobility writes: each keeps the ids the
/// server minted, the counts and receipts of what it wrote, and a value the
/// server defaulted only when the call omitted its argument. Reclassify and
/// the vault writes are in their own files; `moot_reindex` is
/// `V2MaintenanceReply::reindex`. `server` is the authority's outcome data.
pub struct V2DataMobilityConfirmation;
