import SubstrateKernel

// MARK: - CorpusIndexState accessors

public extension CorpusIndexState {

    /// True when this row represents soft-deleted content.
    /// Derived state (BM25, vectors, coverage) has been cleared.
    /// Active-content queries filter this out: `removed == false`.
    var isRemoved: Bool { operationalBitmap & indexBitRemoved != 0 }

    /// True when a removal left this tombstone's vector rows in a family another consumer
    /// claims (bit 16). Meaningful with `isRemoved`; the release sweep clears it once those
    /// rows are deleted.
    var isSharedRowsRetained: Bool { operationalBitmap & indexBitSharedRowsRetained != 0 }

    /// True when the associated corpus_documents row has a non-nil
    /// dense_text column (cached cross-table; maintained by the engine).
    var hasDenseText: Bool { operationalBitmap & indexBitHasDenseText != 0 }

    /// True when BM25 term frequencies and a checkpoint exist for this
    /// content row. The feedCursorRowID sentinel always returns false.
    var isLexicallyIndexed: Bool { operationalBitmap & indexBitLexicallyIndexed != 0 }

    /// The 8-bit coverage mask from bits 4–11.
    /// Bit K (of the 8-bit field) is set when slot K is covered.
    var coverageMask: Int64 {
        BitField.extractField(operationalBitmap,
                              shift: indexCoverageMaskShift,
                              width: indexCoverageMaskWidth)
    }

    /// The 4-bit basis-generation stamp from bits 12–15.
    /// Valid when it matches the current global generation counter.
    var basisGeneration: Int64 {
        BitField.extractField(operationalBitmap,
                              shift: indexGenerationShift,
                              width: indexGenerationWidth)
    }

    /// True when the coverage mask is complete under `configMask` and
    /// the generation stamp matches `currentGeneration`.
    ///
    /// `configMask` is the 8-bit mask of expected slot bits (e.g. 0b11111 for
    /// five slots). The check is:
    ///   `(coverage_mask & configMask) == configMask AND generation == current`
    /// A generation mismatch reads as uncovered regardless of mask bits.
    func isFullyCovered(configMask: Int64, currentGeneration: Int64) -> Bool {
        guard basisGeneration == currentGeneration else { return false }
        return (coverageMask & configMask) == configMask
    }

    /// Return a new bitmap value with the coverage bit for `slotOffset` (K)
    /// set and the basis generation stamped to `generation`. Used by the
    /// engine's coverage write path.
    ///
    /// **Accumulation semantics:** existing coverage bits from *prior providers*
    /// are preserved (ORed in). This means after provider A stamps gen N, the
    /// bitmap may show B and C's bits (set under gen N-1) with the new generation
    /// stamp. Callers of `isFullyCovered` must account for this: if accumulation
    /// of cross-provider bits under a single new-generation stamp is not
    /// acceptable for a given query path, use `clearingCoverageAndGeneration()`
    /// before calling this method. The backfill path (which uses the authoritative
    /// `corpus_provider_coverage` side table) is not affected.
    func settingCoverageSlot(_ slotOffset: Int, generation: Int64) -> Int64 {
        let slotBit: Int64 = 1 << (indexCoverageMaskShift + slotOffset)
        // OR-in the new slot bit (preserves other providers' bits); clear and re-stamp generation.
        let withSlot = operationalBitmap | slotBit
        let clearedGen = withSlot & ~indexGenerationMask
        let genField = (generation & (indexGenerationModulus - 1)) << indexGenerationShift
        return clearedGen | genField
    }

    /// Return a new bitmap value with coverage mask and generation cleared
    /// (all bits 4–15 zeroed). Used by the recompose path when lazy-refresh
    /// must reset before re-stamping.
    func clearingCoverageAndGeneration() -> Int64 {
        operationalBitmap & ~(indexCoverageMask | indexGenerationMask)
    }
}
