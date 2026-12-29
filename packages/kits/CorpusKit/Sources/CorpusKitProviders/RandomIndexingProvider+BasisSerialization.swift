import Foundation
import CorpusKit
import EngramLib
import SubstrateTypes
import SubstrateKernel
import SynapseKit
import SubstrateML

extension RandomIndexingProvider {

    // MARK: Basis serialization

    /// 4-byte magic identifying a Random Indexing basis blob ("RIB1").
    /// Distinct per provider so a blob can never be deserialized by the
    /// wrong provider type — `init(deserializing:)` rejects a mismatch.
    static let basisMagic: [UInt8] = Array("RIB1".utf8)

    /// Serialize the finalized RI basis to a versioned, little-endian blob.
    ///
    /// The RI basis is the `vocab` map (term → context vector) plus the
    /// pooling fit — the IDF table and the corpus-mean direction — so a
    /// reconstructed provider pools queries exactly as the trainer pooled
    /// documents. The model identity and projection seed are also captured
    /// so the reconstructed provider keys to the same Engram bucket.
    ///
    /// Blob layout (after MAGIC + version):
    ///   modelID (string) | modelVersion (string) | projectionSeed (u64)
    ///   | vocab (String→[Float] map, sorted keys)
    ///   | idf (String→Float32 map, sorted keys) | meanDirection ([Float])
    ///
    /// The same trained state produces byte-identical output on the Rust
    /// port (`serialize_basis`), which is the cross-port conformance gate.
    public func serializeBasis() -> Data {
        var w = BasisWriter()
        w.writeMagic(RandomIndexingProvider.basisMagic)
        w.writeByte(basisFormatVersion)
        w.writeString(modelID)
        w.writeString(modelVersion)
        w.writeU64(projectionSeed)
        w.writeStringFloatVectorMap(vocab)
        w.writeStringF32Map(idfTable)
        w.writeFloatArray(meanDirection)
        return w.data
    }

    /// Reconstruct a provider from a serialized RI basis blob.
    ///
    /// The reconstructed provider's `embed`/`embedFloat` output is identical
    /// to the original finalized provider's (round-trip law). The training
    /// counts are not part of the basis, so a reconstructed provider is
    /// read-only for embedding. Throws `CorpusKitError.decodingFailure` on a
    /// truncated blob, a format version other than `basisFormatVersion`, or
    /// a magic mismatch — never crashes.
    public convenience init(deserializing data: Data) throws {
        var r = BasisReader(data)
        try r.expectMagic(RandomIndexingProvider.basisMagic)
        try r.expectVersion(basisFormatVersion)
        let modelID = try r.readString()
        let modelVersion = try r.readString()
        let projectionSeed = try r.readU64()
        let vocab = try r.readStringFloatVectorMap()
        let idf = try r.readStringF32Map()
        let mean = try r.readFloatArray()
        self.init(modelID: modelID, modelVersion: modelVersion, projectionSeed: projectionSeed)
        try validateRestoredVectors(vocab.values)
        guard (mean.isEmpty || mean.count == dimensions), mean.allSatisfy(\.isFinite),
              idf.values.allSatisfy(\.isFinite) else {
            throw CorpusKitError.decodingFailure("RI basis does not match its declared numeric space")
        }
        self.vocab = vocab
        self.idfTable = idf
        self.meanDirection = mean
        self.isFinalized = true
    }

    /// Alternate RI profiles cannot restore another producer's basis or counts.
    /// Custom IDs outside the opt-in profiles are accepted without this check.
    func validateRestoredIdentity(modelID: String, modelVersion: String, seed: UInt64) throws {
        let currentIsAlternate = RIRepresentation.resolve(modelID: self.modelID)?.kind == .int8
        let restoredIsAlternate = RIRepresentation.resolve(modelID: modelID)?.kind == .int8
        if currentIsAlternate || restoredIsAlternate {
            guard modelID == self.modelID, modelVersion == self.modelVersion, seed == projectionSeed else {
                throw CorpusKitError.decodingFailure("RI representation identity mismatch")
            }
        }
    }

    func validateRestoredVectors<S: Sequence>(_ vectors: S) throws where S.Element == [Float] {
        guard vectors.allSatisfy({ $0.count == dimensions && $0.allSatisfy(\.isFinite) }) else {
            throw CorpusKitError.decodingFailure("RI vector does not match its declared dimension")
        }
    }
}
