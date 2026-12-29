import Foundation
import CorpusKit
import EngramLib
import SubstrateTypes
import SubstrateKernel
import SynapseKit
import SubstrateML

extension RandomIndexingProvider {

    // MARK: Maintained counts

    /// 4-byte magic identifying an RI COUNTS blob ("RICT"). RI's accumulated
    /// state — the per-term context vectors plus the document-frequency table —
    /// is everything `finalize()` needs, so the counts blob carries the `vocab`
    /// payload under a distinct magic (a counts row can never be misread as a
    /// basis row) followed by the document count and per-term df.
    static let countsMagic: [UInt8] = Array("RICT".utf8)

    /// Fold one chunk's text into the accumulated context vectors and
    /// document frequencies. RI's accumulation consumes a term sequence, so
    /// the text is tokenized with the canonical `defaultKeywordTokens` and
    /// folded at the canonical `riWindow` — the same per-document step
    /// `trainOnCorpus` runs, minus the finalize.
    public func addToCounts(text: String) {
        train(terms: defaultKeywordTokens(text), window: riWindow)
    }

    /// Serialize the maintained state to a versioned counts blob.
    ///
    /// Blob layout (after MAGIC + version):
    ///   modelID (string) | modelVersion (string) | projectionSeed (u64)
    ///   | vocab (String→[Float] map, sorted keys)
    ///   | documentCount (u32) | documentFrequencies (String→u32 map, sorted keys)
    public func serializeCounts() -> Data {
        var w = BasisWriter()
        writeCountsHeader(&w, vocabulary: vocab)
        return w.data
    }

    /// Emit the counts frame and fields shared by `serializeCounts` and
    /// `decomposeCounts`: everything except which vocabulary map is inline.
    private func writeCountsHeader(_ w: inout BasisWriter, vocabulary: [String: [Float]]) {
        w.writeMagic(RandomIndexingProvider.countsMagic)
        w.writeByte(basisFormatVersion)
        w.writeString(modelID)
        w.writeString(modelVersion)
        w.writeU64(projectionSeed)
        w.writeStringFloatVectorMap(vocabulary)
        w.writeU32(UInt32(counts.documentCount))
        w.writeStringU32Map(counts.documentFrequencies)
    }

    /// Split the counts blob into its fixed header and one entry per term.
    ///
    /// The header is `serializeCounts()` with an EMPTY vocabulary map — so it
    /// stays a decodable RICT blob on its own (a reader that knows nothing
    /// about term rows still gets a valid, empty vocabulary plus the document
    /// count and df table rather than a decode failure or a NULL column).
    ///
    /// Each term's `vector` is exactly the bytes `writeFloatArray` emits for
    /// that term inside the blob: `u32 count` followed by `count` little-endian
    /// f32. Reusing the same writer is deliberate — the per-term bytes are the
    /// cross-port conformance contract, so they must not acquire a second
    /// encoder that could drift from the Rust port.
    public func decomposeCounts() -> (header: Data, terms: [(term: String, vector: Data)])? {
        var headerWriter = BasisWriter()
        writeCountsHeader(&headerWriter, vocabulary: [:])

        let terms = vocab.map { key, value -> (term: String, vector: Data) in
            var vectorWriter = BasisWriter()
            vectorWriter.writeFloatArray(value)
            return (term: key, vector: vectorWriter.data)
        }
        return (header: headerWriter.data, terms: terms)
    }
}
