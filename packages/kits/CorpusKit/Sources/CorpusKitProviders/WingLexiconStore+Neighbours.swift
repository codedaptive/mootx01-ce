import CorpusKit
import CryptoKit
import Foundation
import PersistenceKit
import SubstrateML
import Synchronization

extension WingLexiconStore {
    public func neighbours(wingID: String, term: String, limit: Int = 32) async throws -> WingLexiconRead {
        let modelID = try Self.modelID(wingID: wingID)
        guard (1...32).contains(limit) else { throw WingLexiconError.workLimit }
        let (state, _) = try await current(modelID)
        guard !state.dirty else { throw WingLexiconError.dirty }
        guard let generation = state.generation else { throw WingLexiconError.unavailable }
        try await openPayloadDeclaration()
        let rows = try await storage.rowStore.query(table: "corpus_wing_lexicon_payload",
            where: .and([
                .eq(Column(table: "corpus_wing_lexicon_payload", name: "model_id"), .text(modelID)),
                .eq(Column(table: "corpus_wing_lexicon_payload", name: "generation"), .text(generation)),
                .eq(Column(table: "corpus_wing_lexicon_payload", name: "term"), .text(term))
            ]), orderBy: [], limit: 1, offset: nil)
        let neighbours: [WingLexiconNeighbour]
        if let row = rows.first, case let .blob(payload)? = row["payload"] {
            neighbours = try Self.decode(payload)
        } else { neighbours = [] }
        return WingLexiconRead(wingID: wingID, generation: generation,
            term: term, neighbours: Array(neighbours.prefix(limit)))
    }

    private static func decode(_ data: Data) throws -> [WingLexiconNeighbour] {
        let bytes = [UInt8](data)
        guard bytes.count >= 5, Array(bytes.prefix(4)) == [0x57,0x4c,0x58,0x31],
              bytes[4] <= 32 else { throw WingLexiconError.corruptPayload }
        var offset = 5
        var result: [WingLexiconNeighbour] = []
        for _ in 0..<Int(bytes[4]) {
            guard offset + 2 <= bytes.count else { throw WingLexiconError.corruptPayload }
            let length = Int(bytes[offset]) << 8 | Int(bytes[offset+1]); offset += 2
            guard offset + length + 2 <= bytes.count,
                  let term = String(bytes: bytes[offset..<(offset+length)], encoding: .utf8) else {
                throw WingLexiconError.corruptPayload
            }
            offset += length
            let score = UInt16(bytes[offset]) << 8 | UInt16(bytes[offset+1]); offset += 2
            guard score <= 32_767 else { throw WingLexiconError.corruptPayload }
            result.append(WingLexiconNeighbour(termID: term, encodedScore: Int16(score)))
        }
        guard offset == bytes.count else { throw WingLexiconError.corruptPayload }
        return result
    }
}
