import Foundation
import CorpusKit
import EngramLib
import SubstrateTypes
import SubstrateKernel
import SynapseKit
import SubstrateML

extension RandomIndexingProvider {

    /// Read the counts frame and fields written by `writeCountsHeader`,
    /// returning the inline vocabulary map (empty for a decomposed header).
    /// Installs the restored document-frequency table into `counts` and
    /// clears the pooling fit (the caller finalizes).
    private func readCountsHeader(_ r: inout BasisReader) throws -> [String: [Float]] {
        try r.expectMagic(RandomIndexingProvider.countsMagic)
        try r.expectVersion(basisFormatVersion)
        let storedModelID = try r.readString()
        let storedModelVersion = try r.readString()
        let storedSeed = try r.readU64()
        try validateRestoredIdentity(modelID: storedModelID, modelVersion: storedModelVersion, seed: storedSeed)
        let vocabulary = try r.readStringFloatVectorMap()
        try validateRestoredVectors(vocabulary.values)
        let documentCount = Int(try r.readU32())
        let documentFrequencies = try r.readStringU32Map()
        self.counts = TermDocumentCounts(
            restoredDocumentFrequencies: documentFrequencies, documentCount: documentCount)
        self.idfTable = [:]
        self.meanDirection = []
        self.isFinalized = false
        return vocabulary
    }

    /// Rehydrate from a header plus per-term entries — inverse of
    /// `decomposeCounts()`.
    ///
    /// The header is validated exactly as `restoreCounts(from:)` validates a
    /// full blob, so a mismatched provider or format version still fails
    /// closed. Term order is irrelevant: the result is a dictionary, and only
    /// the blob WRITER needs the UTF-8 byte ordering that keeps the two ports
    /// byte-identical.
    public func restoreCounts(header: Data, terms: [(term: String, vector: Data)]) throws {
        var rebuilt: [String: [Float]] = [:]
        rebuilt.reserveCapacity(terms.count)
        for entry in terms {
            var vectorReader = BasisReader(entry.vector)
            rebuilt[entry.term] = try vectorReader.readFloatArray()
        }
        try validateRestoredVectors(rebuilt.values)
        var headerReader = BasisReader(header)
        _ = try readCountsHeader(&headerReader)
        self.vocab = rebuilt
    }

    /// Restore the accumulated context vectors and document frequencies in
    /// place from a counts blob, so incremental maintenance resumes after a
    /// restart. Throws `CorpusKitError.decodingFailure` on a bad blob — never
    /// crashes.
    public func restoreCounts(from data: Data) throws {
        var r = BasisReader(data)
        self.vocab = try readCountsHeader(&r)
    }

    /// Maintained vocabulary size for the growth trigger.
    public var countsVocabularySize: Int { vocab.count }

    public func countsContainsTerm(_ term: String) -> Bool {
        vocab[term] != nil
    }

    /// Derive the serving basis from restored counts: the RICT payload holds
    /// the complete accumulated state (context vectors, document frequencies,
    /// document count), and `finalize()` is a pure function of it, so the
    /// basis it fits is byte-identical to one trained from scratch over the
    /// same accumulated corpus. Returns `true`.
    public func finalizeFromCounts() -> Bool {
        finalize()
        return true
    }

    /// RI's float in-place accumulation is order-sensitive: float addition is not
    /// associative, so folding additional texts into a restored vocab can produce
    /// context vectors that differ by a floating-point rounding step from a
    /// from-scratch fold in canonical document order. For RI the correct retrain
    /// path is restore-only — the RICT blob holds the complete accumulated state,
    /// so no delta is applied after restore.
    ///
    /// This explicit `false` records the reason on the override; the protocol
    /// default is also `false`, but the override keeps the next reader from
    /// assuming RI is commutative.
    public var countsDeltaFoldSafe: Bool { false }
}
