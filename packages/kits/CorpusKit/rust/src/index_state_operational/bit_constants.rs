// bit_constants.rs: the operational-bitmap bit constants and the feed-cursor sentinel bitmap; data, kept together as one table.

/// Bit 0: content is soft-deleted.
pub const INDEX_BIT_REMOVED: i64 = 1 << 0;

/// Bit 1: corpus_documents.dense_text IS NOT NULL.
pub const INDEX_BIT_HAS_DENSE_TEXT: i64 = 1 << 1;

/// Bit 2: BM25 checkpoint exists (lexically indexed).
pub const INDEX_BIT_LEXICALLY_INDEXED: i64 = 1 << 2;

// Bit 3 reserved (passages).

/// Coverage-mask shift (bits 4–11).
pub const INDEX_COVERAGE_MASK_SHIFT: u32 = 4;
/// Coverage-mask field width (8 bits).
pub const INDEX_COVERAGE_MASK_WIDTH: u32 = 8;
/// Full coverage-mask bitmask (0x0FF0 = bits 4–11).
pub const INDEX_COVERAGE_MASK: i64 = 0xFF << 4;

/// Basis-generation field shift (bits 12–15).
pub const INDEX_GENERATION_SHIFT: u32 = 12;
/// Basis-generation field width (4 bits).
pub const INDEX_GENERATION_WIDTH: u32 = 4;
/// Full generation-field bitmask (0xF000 = bits 12–15).
pub const INDEX_GENERATION_MASK: i64 = 0xF << 12;
/// Modulus for the 4-bit generation counter (values 0–15).
pub const INDEX_GENERATION_MODULUS: i64 = 16;

/// Bit 16: a tombstone (removed bit also set) whose vector rows were left in a
/// representation family another consumer claims. The remove path sets it only
/// together with the removed bit. The release sweep on reconcile deletes the
/// rows once no other consumer claims the family, then clears this bit; the
/// removed bit stays set for the life of the tombstone.
pub const INDEX_BIT_SHARED_ROWS_RETAINED: i64 = 1 << 16;

/// The feedCursorRowID sentinel always carries a zero bitmap.
pub const FEED_CURSOR_BITMAP: i64 = 0;
