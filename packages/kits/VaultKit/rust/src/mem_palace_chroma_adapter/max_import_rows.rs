/// Maximum SQLite rows read across the WHOLE import (both chroma
/// collections plus both knowledge-graph tables), not per query.
///
/// 20,000,000 against a measured 506,204 rows for the whole real palace —
/// a 39.5x factor. A palace would need roughly 2,000,000 embeddings to
/// reach it.
pub const MAX_IMPORT_ROWS: usize = 20_000_000;
