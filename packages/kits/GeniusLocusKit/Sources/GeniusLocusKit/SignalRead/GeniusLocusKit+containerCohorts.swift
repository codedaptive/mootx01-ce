import CorpusKit
import Foundation
import LocusKit
import QueueKit
import SynapseKit
import SubstrateTypes

extension GeniusLocusKit {
    internal func containerCohorts(_ handle: EstateHandle, modelID: String,
                                  maxSources: Int) async throws -> [String: ContainerCohort] {
        let estate = try estate(for: handle)
        guard let vectors = vectorStores[handle] else { return [:] }
        var output: [String: ContainerCohort] = [:]
        var cursor: String?
        var count = 0
        repeat {
            let page = try await estate.activeDrawersAfter(id: cursor, limit: 256)
            guard !page.isEmpty else { break }
            cursor = page.last?.id
            let candidates = page.filter { row in
                let tier = (row.adjectiveBitmap >> 6) & 0x3f
                return (row.adjectiveBitmap & 0x3f) <= 3 && (tier == 0 || tier == 16)
                    && row.tombstonedAt == nil
            }
            // A drawer CorpusKit has tombstoned joins no cohort, so its count and its
            // centroid contribution are dropped with it. The checkpoint revision then
            // no longer matches the cohort, and that container is skipped until the
            // next rebuild.
            let tombstoned = try await liveContentFilter(for: handle).removed(among: Set(candidates.map(\.id)))
            let eligible = tombstoned.isEmpty ? candidates : candidates.filter { !tombstoned.contains($0.id) }
            count += eligible.count
            guard count <= maxSources, !Task.isCancelled else { throw CancellationError() }
            let spans = try await vectors.spanVectors(itemIDs: eligible.map(\.id), modelID: modelID)
            for row in eligible {
                let currentVersion = SpanContentVersion.fnv1a64(row.content)
                let live = (spans[row.id] ?? []).filter { $0.contentVersion == currentVersion }
                guard !live.isEmpty else { continue }
                var parent = UUID(uuidString: row.parentNodeId)
                while let nodeID = parent, let node = try await estate.nodeStore.getNode(id: nodeID) {
                    guard !node.isTombstoned else { break }
                    let key = node.id.uuidString.lowercased()
                    var cohort = output[key] ?? ContainerCohort()
                    cohort.sourceIDs.append(row.id)
                    cohort.identities.insert(
                        "\(row.id):\(row.parentNodeId):\(currentVersion):\(live.count)")
                    for span in live {
                        if cohort.sum.isEmpty {
                            cohort.sum = [Float](repeating: 0, count: span.int8.count)
                        }
                        guard cohort.sum.count == span.int8.count else {
                            throw ContainerCentroidError.incompatibleSpace
                        }
                        for i in span.int8.indices {
                            cohort.sum[i] += Float(span.int8[i]) * span.scale
                        }
                        cohort.spanCount += 1
                    }
                    output[key] = cohort
                    parent = node.parentId
                }
            }
            if page.count < 256 { break }
        } while true
        for nodeID in output.keys {
            if var cohort = output[nodeID] {
                cohort.sourceIDs.sort()
                output[nodeID] = cohort
            }
        }
        return output
    }
}
