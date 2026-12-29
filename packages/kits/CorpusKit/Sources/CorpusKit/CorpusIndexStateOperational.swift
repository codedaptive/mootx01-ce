// CorpusIndexStateOperational.swift
//
// Operational bitmap layout for corpus_index_state. This file is one table of
// related constants (the bit and field values below and `feedCursorBitmap`),
// kept together under the small-files rule. The accessors are in
// CorpusIndexState+Operational.swift; the slot registry is
// `coverageMaskBitOffset(for:)` in CoverageMaskBitOffset.swift.
//
// ## Design tenet
//
// Every new per-row boolean or small-enum lifecycle flag on
// corpus_index_state enters as a bit allocation here. No new column is
// added to the schema once this column exists; the 64-bit growth reserve
// absorbs new flags at zero schema-migration cost. This is the same
// discipline LocusKit's Drawer.operationalBitmap applies across hundreds
// of content rows — open bitmap space means features without migration
// overhead.
//
// ## Bit layout (see also CorpusKit/docs/BITMAP_LAYOUT.md)
//
// bit  0     removed            — content is soft-deleted; derived state cleared.
// bit  1     has_dense_text     — corpus_documents.dense_text IS NOT NULL.
// bit  2     lexically_indexed  — BM25 checkpoint exists for this content.
// bit  3     RESERVED           — passages participation (CORPUSKIT_STANDALONE_PASSAGES).
// bits 4–11  coverage_mask      — 8-bit slot mask; bit (4+K) = slot K covered.
// bits 12–15 basis_generation   — 4-bit global-generation stamp; mismatch = uncovered.
// bits 16–63 RESERVED           — growth reserve; extend BITMAP_LAYOUT.md before use.
//
// ## Coverage mask registry (modelID → coverage-mask bit offset K, bit position = 4+K)
//
// K=0  corpus-ri-v1         (RandomIndexing)
// K=1  corpus-ppmi-v1       (PPMI — retired family; the bit stays reserved)
// K=2  corpus-lsa-v1        (LSA)
// K=3  corpus-nmf-v1        (NMF — retired family; the bit stays reserved)
// K=4  corpus-fdc-v1        (FDC — retired family; the bit stays reserved)
// K=5  corpus-deterministic (Deterministic / FloatSimHash)
// K=6  RESERVED             (never assigned)
// K=7  RESERVED             (nlEmbedding / nlContextual)
//
// Slots beyond K=7 fall back to the corpus_provider_coverage side table
// (hybrid: bitmap-accelerated for the common 8 slots, table-backed for overflow).
//
// ## Basis generation semantics
//
// The global generation counter (0–15) is stored in corpus_bitmap_generation.
// Each basis retrain increments it. A content row's coverage_mask is valid
// ONLY when its 4-bit basis_generation matches the current global generation;
// a mismatch reads as "uncovered" (no estate-wide write on retrain).
// Lazy rewrite: when backfill re-covers a content row under the new basis,
// it stamps the new coverage bits AND the new generation in the same
// transaction. Wraparound at 16: a rare full-sweep clears all coverage bits
// and resets all generation stamps to 0 (see CoverageSweep in BITMAP_LAYOUT.md).

import SubstrateKernel

// MARK: - Bit constants

/// Bit 0: content is soft-deleted. Derived state (BM25, vectors, coverage)
/// has been cleared. Set by the engine's remove path; cleared on re-ingest.
/// The corpus_index_state row is RETAINED as a tombstone so the active-content
/// filter (WHERE removed = 0) can distinguish removed from never-indexed rows.
internal let indexBitRemoved: Int64 = 1 << 0

/// Bit 1: corpus_documents.dense_text IS NOT NULL for this content row.
/// Cross-table cache — maintained by the engine in the same write path that
/// sets or clears dense_text on corpus_documents. Skew-impossible: the engine
/// orchestrates both stores and both writes travel together.
internal let indexBitHasDenseText: Int64 = 1 << 1

/// Bit 2: content has been structurally indexed (BM25 checkpoint exists).
/// Set in the same transaction as the index-state checkpoint advance;
/// cleared (to 0) when the remove path soft-deletes the row.
/// The feedCursorRowID sentinel row always carries this bit = 0.
internal let indexBitLexicallyIndexed: Int64 = 1 << 2

// Bit 3 is RESERVED for passages participation (CORPUSKIT_STANDALONE_PASSAGES).
// Do not allocate until that feature compiles into this build.

/// Coverage-mask field: 8 bits at positions 4–11 (one bit per registered slot).
/// Bit (4 + K) is set when slot K has been covered under the current basis
/// generation. See the registry in BITMAP_LAYOUT.md for the modelID → K mapping.
internal let indexCoverageMaskShift: Int = 4
internal let indexCoverageMaskWidth: Int = 8
/// Full coverage-mask bitmask (0x0FF0 = bits 4–11).
internal let indexCoverageMask: Int64 = 0xFF << 4

/// Basis-generation sub-field: 4 bits at positions 12–15 (values 0–15).
/// Stamps the global generation counter at the time coverage was written.
/// A mismatch with the current global generation reads as uncovered — no
/// estate-wide write needed on retrain.
internal let indexGenerationShift: Int = 12
internal let indexGenerationWidth: Int = 4
/// Full generation-field bitmask (0xF000 = bits 12–15).
internal let indexGenerationMask: Int64 = 0xF << 12
/// Maximum value before wraparound (4 bits = 0–15).
internal let indexGenerationModulus: Int64 = 16

/// Bit 16: the tombstone's vector rows may have been left in a representation family
/// another consumer claims. Set only together with `indexBitRemoved`, by the remove path
/// and the physical-removal rebuild, when that path found at least one claimed family
/// among this engine's slots (`sharedRepresentationFamilies()` non-empty). The release
/// sweep (`releaseRetainedSharedRows`, run on every reconcile) deletes the rows once no
/// foreign claim holds their family, then clears this bit. Bits 17–63 are unallocated.
internal let indexBitSharedRowsRetained: Int64 = 1 << 16

/// The feedCursorRowID sentinel always carries a zero bitmap: no lifecycle
/// bits, no coverage, no generation.
internal let feedCursorBitmap: Int64 = 0
