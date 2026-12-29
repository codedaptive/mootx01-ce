/// The fact-extraction cycle a build yields, typed so the fact worker can
/// tell a closed estate (`EstateNotOpen`) from a failure.
pub(crate) type FactCycle = crate::runtime::TypedFactExtractionCycle;
