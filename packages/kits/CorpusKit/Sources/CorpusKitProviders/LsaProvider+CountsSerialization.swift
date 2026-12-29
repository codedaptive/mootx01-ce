import Foundation
import CorpusKit
import EngramLib
import SubstrateTypes
import SubstrateKernel
import SubstrateML
import SynapseKit

extension LsaProvider {

    // MARK: Counts serialization (incremental-counts change set)

    /// 4-byte magic identifying an LSA COUNTS blob ("LSAC"). Distinct from the
    /// basis magic ("LSB1"): the counts blob persists only the lightweight
    /// trigger anchors — the maintained vocabulary and document count — NOT the
    /// derived SVD basis. LSA's heavy factorization input (the per-document TF
    /// rows) is re-derived by re-tokenizing the corpus at refactor, so it is
    /// deliberately not persisted here. The persisted vocab/doc-count let the vocab-growth retrain trigger
    /// read current vocab size cheaply and survive a restart.
    static let countsMagic: [UInt8] = Array("LSAC".utf8)

    /// Serialize the maintained trigger anchors (vocabulary + document count) to
    /// a versioned, little-endian blob. Byte-identical to the Rust
    /// `serialize_counts` (UTF-8-byte-sorted vocab map, fixed field order).
    ///
    /// Blob layout (after MAGIC + version):
    ///   modelID (string) | modelVersion (string) | projectionSeed (u64)
    ///   | documentCount (u32) | vocab (String→u32 map, byte-sorted keys)
    public func serializeCounts() -> Data {
        var w = BasisWriter()
        w.writeMagic(LsaProvider.countsMagic)
        w.writeByte(basisFormatVersion)
        w.writeString(modelID)
        w.writeString(modelVersion)
        w.writeU64(projectionSeed)
        w.writeU32(UInt32(counts.documentCount))
        w.writeStringU32Map(counts.vocab)
        return w.data
    }

    /// Restore the maintained vocabulary + document count from a counts blob
    /// into this provider, so incremental maintenance resumes across a restart.
    /// Does not touch the SVD basis (derived separately at refactor). Throws
    /// `CorpusKitError.decodingFailure` on a truncated blob, unknown version, or
    /// magic mismatch — never crashes.
    public func restoreCounts(from data: Data) throws {
        var r = BasisReader(data)
        try r.expectMagic(LsaProvider.countsMagic)
        try r.expectVersion(basisFormatVersion)
        _ = try r.readString()  // modelID — header for validation; row is keyed by it
        _ = try r.readString()  // modelVersion
        _ = try r.readU64()     // projectionSeed
        let documentCount = Int(try r.readU32())
        let vocab = try r.readStringU32Map()
        self.counts = TermDocumentCounts(restoredVocab: vocab, documentCount: documentCount)
    }
}
