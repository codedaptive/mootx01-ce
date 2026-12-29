/// Validated ordering values for `moot_memory_search`. "byRelevanceDesc" is accepted
/// as a distinct input spelling; the service maps it to ByEventTimeDesc because the
/// scored unionBest path already owns final relevance ordering. Unknown spellings are
/// rejected at decode with -32602.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2SearchOrdering { ByEventTimeDesc, ByEventTimeAsc, ByRoomAsc, ByRelevanceDesc }
