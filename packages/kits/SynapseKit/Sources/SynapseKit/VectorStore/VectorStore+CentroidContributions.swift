// VectorStore+CentroidContributions.swift
// Per-item serving vectors that feed container centroids.

import Foundation
import PersistenceKit

extension VectorStore {
    /// Reads only requested source IDs and current generations. Container rows
    /// never feed themselves. Binary means use -1/+1 bit coordinates, preserving
    /// Hamming-space information without mixing it with a float lane.
    public func centroidContributions(itemIDs: [String]) async throws -> [CentroidVectorContribution] {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        var output: [CentroidVectorContribution] = []
        var generations: [String: Int64] = [:]
        let ids = Array(Set(itemIDs)).sorted()
        for start in stride(from: 0, to: ids.count, by: 256) {
            let chunk = Array(ids[start..<min(start + 256, ids.count)])
            let rows = try await storage.rowStore.query(table: "vectors",
                where: .in(Column(table: "vectors", name: "item_id"), chunk.map(TypedValue.text)),
                orderBy: [], limit: nil, offset: nil)
            for row in rows {
                guard case let .int(kind)? = row["kind"], kind != 3 else { continue }
                guard (0...2).contains(kind), case let .text(item)? = row["item_id"],
                      case let .text(model)? = row["model_id"], case let .text(version)? = row["model_version"],
                      case let .int(generation)? = row["generation"], case let .int(index)? = row["vector_index"],
                      case let .int(dim)? = row["dim"], dim > 0, index >= 0,
                      case let .blob(bytes)? = row["payload"] else { throw ContainerVectorError.invalidVector }
                let serving: Int64
                if let found = generations[model] { serving = found }
                else { serving = try await _servingGeneration(for: model); generations[model] = serving }
                guard serving == generation else { continue }
                var coefficients: [Float] = []
                var contentVersion: String?
                if kind == 0 {
                    guard bytes.count == (Int(dim) + 7) / 8 else { throw ContainerVectorError.invalidVector }
                    coefficients = (0..<Int(dim)).map { (bytes[$0 / 8] & (1 << ($0 % 8))) == 0 ? -1 : 1 }
                } else if kind == 1 {
                    guard bytes.count == Int(dim) * 4 else { throw ContainerVectorError.invalidVector }
                    coefficients = stride(from: 0, to: bytes.count, by: 4).map { i in
                        Float(bitPattern: UInt32(bytes[i]) | UInt32(bytes[i+1]) << 8 | UInt32(bytes[i+2]) << 16 | UInt32(bytes[i+3]) << 24)
                    }
                } else {
                    guard bytes.count == Int(dim), case let .float(scale)? = row["scale"], scale.isFinite, scale >= 0 else {
                        throw ContainerVectorError.invalidVector
                    }
                    coefficients = bytes.map { Float(Int8(bitPattern: $0)) * Float(scale) }
                    if case let .text(ext)? = row["ext"], !ext.isEmpty {
                        guard let span = Self.decodeSpanExt(ext) else { throw ContainerVectorError.invalidVector }
                        contentVersion = span.contentVersion
                    }
                }
                guard coefficients.allSatisfy(\.isFinite) else { throw ContainerVectorError.invalidVector }
                let slot = contentVersion == nil ? index : -1
                let space = "\(model.utf8.count):\(model)|\(version.utf8.count):\(version)|\(generation)|\(kind)|\(slot)|\(dim)"
                output.append(.init(itemID: item, modelID: model, modelVersion: version, generation: generation,
                    spaceID: space, contentVersion: contentVersion, coefficients: coefficients, vectorIndex: index))
            }
        }
        for (model, generation) in generations {
            guard try await _servingGeneration(for: model) == generation else { throw ContainerVectorError.generationChanged }
        }
        return output.sorted { ($0.itemID, $0.spaceID, $0.vectorIndex) < ($1.itemID, $1.spaceID, $1.vectorIndex) }
    }
}
