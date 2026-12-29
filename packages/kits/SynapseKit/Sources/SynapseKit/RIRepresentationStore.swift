import Foundation
import PersistenceKit
import SubstrateKernel

extension VectorStore {
    /// Write one explicitly identified RI representation through the
    /// generation-aware payload store. Repeated keys remain idempotent.
    public func addRIRepresentation(
        itemID: String, vectorIndex: UInt32, vector: [Float],
        representation: RIRepresentation, filedAt: Date
    ) async throws {
        // Finite floats only (SPEC B-13g): the typed refusal comes before the
        // profile's own shape check so a NaN reads as nonFiniteVector.
        try VectorPayload.requireFinite(vector, "addRIRepresentation(\(itemID), \(vectorIndex))")
        let payload = try representation.encode(vector)
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        try await addPayload(itemID: itemID, vectorIndex: vectorIndex, payload: payload,
                             modelID: representation.modelID, modelVersion: representation.modelVersion,
                             filedAt: filedAt)
    }

    /// Rank only the selected profile's serving rows. Admission occurs before
    /// top-k and payload scoring; shadow rows remain invisible until publication.
    public func findNearestRIRepresentation(
        probe: [Float], representation: RIRepresentation, limit: Int,
        acceptingItemID: @escaping @Sendable (String) -> Bool = { _ in true }
    ) async throws -> [VectorMatch] {
        try representation.validateVector(probe)
        guard limit > 0 else { return [] }
        let probeNorm = FloatVecOps.dot(probe, probe).squareRoot()
        guard probeNorm.isFinite else {
            throw SynapseKitError.invalidPayload("RI query norm is not finite")
        }
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        let generation = try await _servingGeneration(for: representation.modelID)
        let predicate = StoragePredicate.and([
            .eq(Column(table: "vectors", name: "model_id"), .text(representation.modelID)),
            .eq(Column(table: "vectors", name: "generation"), .int(generation)),
            // A provider may also own its ordinary binary projection. It is a
            // separate representation and never competes in this numeric lane.
            .not(.eq(Column(table: "vectors", name: "kind"), .int(Int64(VectorKind.binary.rawValue))))
        ])
        struct Ranked {
            let itemID: String
            let vectorIndex: Int64
            let distance: Float
            let hash: UInt64
        }
        func precedes(_ lhs: Ranked, _ rhs: Ranked) -> Bool {
            if lhs.distance != rhs.distance { return lhs.distance < rhs.distance }
            if lhs.hash != rhs.hash { return lhs.hash < rhs.hash }
            if lhs.itemID != rhs.itemID { return lhs.itemID < rhs.itemID }
            return lhs.vectorIndex < rhs.vectorIndex
        }
        var best: [Ranked] = []
        let pageSize = 256
        var offset = 0
        while true {
            let rows = try await storage.rowStore.query(
                table: "vectors", where: predicate,
                orderBy: [OrderClause(column: Column(table: "vectors", name: "item_id"), direction: .ascending),
                          OrderClause(column: Column(table: "vectors", name: "vector_index"), direction: .ascending)],
                limit: pageSize, offset: offset)
            for row in rows {
                guard case let .text(itemID)? = row["item_id"] else {
                    throw SynapseKitError.invalidPayload("RI row has no source identity")
                }
                // Authorization/coverage admission precedes payload decoding,
                // scoring, and the bounded candidate frontier.
                guard acceptingItemID(itemID) else { continue }
                guard case let .text(version)? = row["model_version"], version == representation.modelVersion,
                      case let .int(vectorIndex)? = row["vector_index"], vectorIndex >= 0,
                      case let .int(dimension)? = row["dim"], dimension == Int64(representation.dimensions),
                      let payload = Self.decodePayload(from: row) else {
                    throw SynapseKitError.invalidPayload("Malformed RI row for \(representation.rawValue)")
                }
                let candidate = try representation.decode(payload)
                let candidateNorm = FloatVecOps.dot(candidate, candidate).squareRoot()
                let dot = FloatVecOps.dot(probe, candidate)
                let denominator = probeNorm * candidateNorm
                guard candidateNorm.isFinite, dot.isFinite, denominator.isFinite else {
                    throw SynapseKitError.invalidPayload("RI stored vector norm is not finite")
                }
                let distance: Float = denominator > 0 ? 1 - min(max(dot / denominator, -1), 1) : 1
                let entry = Ranked(itemID: itemID, vectorIndex: vectorIndex,
                                   distance: distance, hash: fnv1a64(payload.bytes))
                if best.count >= limit, !precedes(entry, best[best.count - 1]) { continue }
                var insertion = best.count
                while insertion > 0, precedes(entry, best[insertion - 1]) { insertion -= 1 }
                best.insert(entry, at: insertion)
                if best.count > limit { best.removeLast() }
            }
            guard rows.count == pageSize else { break }
            offset += rows.count
        }
        guard try await _servingGeneration(for: representation.modelID) == generation else {
            throw SynapseKitError.invalidPayload("RI serving generation changed during read")
        }
        // VectorMatch.distance is an Int, so the cosine distance in [0, 2] is
        // carried as a fixed-point value: scaled by 10 000 and rounded (four
        // decimal places). Ranking already happened on the Float distance.
        return best.map {
            VectorMatch(itemID: $0.itemID, distance: VectorMatch.floatLaneDistance($0.distance),
                        modelID: representation.modelID, generation: generation)
        }
    }
}
