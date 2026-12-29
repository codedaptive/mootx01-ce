/// The most hits one `search` source may ask its door for: the recall
/// family's pool ceiling (`moot_recall_precise` and `moot_recall_temporal` cap
/// `pool` at 500). A denial-of-service guard on one GLK recall.
pub const SEARCH_LIMIT_CEILING: i64 = 500;
