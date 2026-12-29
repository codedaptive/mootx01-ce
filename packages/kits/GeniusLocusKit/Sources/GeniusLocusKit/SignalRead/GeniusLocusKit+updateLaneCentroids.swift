// Over 150 lines: updateLaneCentroids(_:sourceIDs:removing:rebuild:keyed:now:maxSources:) is one function; splitting its body would be a logic change. The private helpers and member-stream constants only it uses stay with it.

import CorpusKit
import Foundation
import LocusKit
import QueueKit
import SynapseKit
import SubstrateTypes

extension GeniusLocusKit {
    private static var memberStream: StreamID { StreamID(rawValue: "p05-container-members") }
    /// Member rows a rebuild writes per commit. A rebuild writes them ahead of
    /// its lane rows, under incarnations no lane row names yet, so they are
    /// inert until the lane commit lands and need not share its transaction.
    private static let rebuildMemberCommitSize = 20_000
    /// Sources a rebuild folds between two progress reports to the host's
    /// `CentroidRebuildProgressObserver`.
    private static let rebuildProgressInterval = 10_000

    /// A scoped LSA basis (`lsa-v1/<wing id>`) cannot contribute outside its
    /// own wing: true when the lane's basis names a wing that is not among the
    /// drawer's ancestors.
    private static func laneOutsideScopedBasis(_ first: CentroidVectorContribution, ancestors: [LocusKit.Node]) -> Bool {
        first.modelID.hasPrefix("lsa-v1/") && !ancestors.contains(where: {
            $0.depth == 1 && first.modelID == "lsa-v1/" + $0.id.uuidString.lowercased()
        })
    }

    /// Fold `sourceIDs` into the container-centroid lanes and publish what changed.
    ///
    /// Reads only the lane rows the batch reaches (by key) and the member rows
    /// of the batch's sources: by key when `keyed`, by source prefix otherwise.
    /// A `rebuild` reads every lane row instead and folds from nothing. Every
    /// lane row, member row and legacy Arctic checkpoint the call changes
    /// lands in one `QueueCheckpointStore.commit`, fenced by the bytes each
    /// lane row held when read, so a concurrent fold makes this one throw and
    /// the estate owed a rebuild rather than half-applied.
    ///
    /// - Parameter keyed: add/replace folds only (`removing == false`,
    ///   `rebuild == false`). See `foldContainerCentroidSources(freshlyEncoded:)`
    ///   for when that is exact.
    ///
    /// A `rebuild` folds every active drawer of the estate, read page by page
    /// (`sourceIDs` is ignored), and stops with `CancellationError` past
    /// `maxSources`.
    internal func updateLaneCentroids(_ handle: EstateHandle, sourceIDs: [String], removing: Bool,
                                     rebuild: Bool, keyed requestedKeyed: Bool, now: Date,
                                     maxSources: Int = .max) async throws -> ContainerBuildReport {
        try requireMounted(handle, verb: "foldContainerCentroidSources")
        guard let vectors = vectorStores[handle] else { throw ContainerVectorError.invalidVector }
        let estate = try estate(for: handle), checkpoints = try await factCheckpoints(handle)
        let stamp = HLC(physicalTime: EpochMillis.from(now), logicalCount: 0, nodeID: 0)
        let ids = Array(Set(sourceIDs)).sorted(), selected = Set(ids)
        let keyed = requestedKeyed && !removing && !rebuild
        let arcticModel = spanRerankSources[handle]?.encoder.modelID
        // Lane rows as read. `bytes` fences the commit; `row` is nil for a row
        // this build cannot decode (an older format), which is overwritten.
        var previous: [String: (row: LaneCentroidCheckpoint?, bytes: Data)] = [:]
        var states: [String: LaneCentroidCheckpoint] = [:]
        var touched: Set<String> = [], requestedKeys: Set<String> = [], known: Set<String> = []
        // Member row id -> its new row, or nil to delete it.
        var memberWrites: [String: LaneMemberRow?] = [:]
        var owesRebuild = false

        var servingGenerations: [String: Int64] = [:]
        // One encoder for every row this call writes: the encoder carries no
        // state between calls, and building one per row cost more than the
        // encoding.
        let encoder = JSONEncoder()
        // Lane keys per (container, space). A key is a digest of its
        // container and space only, and a rebuild asks for it once per
        // (source, ancestor, lane): millions of digests for a few hundred
        // distinct keys.
        struct LaneRef: Hashable { let node: UUID; let space: String }
        var laneKeys: [LaneRef: String] = [:]
        func laneKey(_ node: LocusKit.Node, _ space: String) -> String {
            let ref = LaneRef(node: node.id, space: space)
            if let key = laneKeys[ref] { return key }
            let key = LaneCentroidCheckpoint.key(nodeID: node.id.uuidString.lowercased(), spaceID: space)
            laneKeys[ref] = key
            return key
        }
        // Containers as read, nil for one that does not exist: a drawer's
        // ancestry is a handful of containers every sibling shares.
        var nodeCache: [UUID: LocusKit.Node?] = [:]
        // A lane row as read, with its model's serving generation (nil when
        // the row could not be decoded).
        func admit(_ key: String, _ bytes: Data, row: LaneCentroidCheckpoint?, serving: Int64?) {
            centroidCheckpointRowsRead += 1; centroidCheckpointBytesRead += bytes.count
            previous[key] = (row, bytes)
            guard let row else { owesRebuild = true; return }
            guard row.accumulator.sourceCount > 0 else { return }
            // A state built on a retired span generation cannot be folded into; it
            // is dropped (retired at publish) and the estate is owed a rebuild.
            if serving != row.generation {
                touched.insert(key); owesRebuild = true
            } else {
                states[key] = row
            }
        }
        // The lane keys not yet asked for; each lane row is asked for once, present or absent.
        func unrequested(_ keys: [String]) -> [JobID] {
            let fresh = Set(keys).subtracting(requestedKeys).sorted()
            requestedKeys.formUnion(fresh)
            return fresh.map { JobID(rawValue: $0) }
        }
        let liveInputs = try await vectors.centroidContributions(itemIDs: rebuild ? [] : ids)
        let knownInputs = Dictionary(grouping: liveInputs, by: { [$0.itemID, $0.spaceID] })
        // A member row read for a selected source. One that belongs to its
        // lane's live incarnation is subtracted, so the add step below
        // re-places the source under its current ancestry and vectors; any
        // other is left over from an earlier incarnation and is deleted.
        func settle(memberID: String, sourceID: String, laneKey: String, bytes: Data) {
            centroidCheckpointRowsRead += 1; centroidCheckpointBytesRead += bytes.count
            memberWrites[memberID] = .some(nil)
            guard let member = try? JSONDecoder().decode(LaneMemberRow.self, from: bytes),
                  var state = states[laneKey], state.incarnation == member.incarnation else { return }
            known.insert(sourceID)
            let input = knownInputs[[sourceID, state.accumulator.spaceID]] ?? []
            var sum = Array(repeating: Float.zero, count: state.accumulator.sum.count)
            for row in input where row.coefficients.count == sum.count { for i in sum.indices { sum[i] += row.coefficients[i] } }
            let fingerprint = CorpusContentDigest.digest(Self.coefficientIdentityBytes(input.map(\.coefficients)))
            state.accumulator.remove(sourceID: sourceID, contribution: member.contribution,
                knownSum: input.isEmpty ? nil : sum, knownCount: input.count, knownRevision: fingerprint)
            if let token = member.arcticToken { state.arctic.remove(token) }
            states[laneKey] = state; touched.insert(laneKey)
        }

        if rebuild {
            for bytes in try await checkpoints.payloads(stream: Self.centroidStream) {
                guard let identity = try? JSONDecoder().decode(LaneIdentity.self, from: bytes) else { continue }
                centroidCheckpointRowsRead += 1; centroidCheckpointBytesRead += bytes.count
                previous[identity.key] = (try? JSONDecoder().decode(LaneCentroidCheckpoint.self, from: bytes), bytes)
                touched.insert(identity.key); requestedKeys.insert(identity.key)
            }
        } else {
            // No lane checkpoint and no refresh token: an estate whose drawers
            // were vectored before it ever built centroids, so a fold of this
            // batch alone cannot be the whole picture. An estate born empty
            // carries the clean token from its first wiring and folds every
            // source keyed from nothing (`noteContainerCentroidsBornEmpty`).
            if !(try await checkpoints.hasCheckpoint(stream: Self.centroidStream, idPrefix: LaneCentroidCheckpoint.keyPrefix)),
               try await checkpoints.read(id: Self.centroidRefreshID, stream: Self.centroidRefreshStream) == nil {
                owesRebuild = true
            }
            if !keyed {
                // Every lane each selected source sits in now, by its member rows.
                var found: [(memberID: String, sourceID: String, laneKey: String, bytes: Data)] = []
                for id in ids {
                    let prefix = LaneMemberRow.prefix(sourceID: id)
                    for (memberID, bytes) in try await checkpoints.payloads(stream: Self.memberStream, idPrefix: prefix) {
                        found.append((memberID.rawValue, id, String(memberID.rawValue.dropFirst(prefix.count)), bytes))
                    }
                }
                for (id, bytes) in try await checkpoints.payloadsByID(stream: Self.centroidStream, ids: unrequested(found.map(\.laneKey))) {
                    let row = try? JSONDecoder().decode(LaneCentroidCheckpoint.self, from: bytes)
                    var serving: Int64?
                    if let row {
                        if servingGenerations[row.modelID] == nil {
                            servingGenerations[row.modelID] = try await vectors.servingGeneration(for: row.modelID)
                        }
                        serving = servingGenerations[row.modelID]
                    }
                    admit(id.rawValue, bytes, row: row, serving: serving)
                }
                for row in found { settle(memberID: row.memberID, sourceID: row.sourceID, laneKey: row.laneKey, bytes: row.bytes) }
            }
        }
        if removing && !selected.isSubset(of: known) { owesRebuild = true }
        if !removing {
            // A rebuild's sources: the estate's active drawers, a page at a
            // time, so each drawer is read once and none is held past its page.
            // Its progress total is the drawer row count, an upper bound
            // (tombstoned rows are not read); the last report gives the true one.
            let progressTotal = rebuild && centroidRebuildProgressObservers[handle] != nil
                ? try await estate.countDrawerRows() : 0
            var start = 0, cursor: String?, reported = 0
            while true {
                try Task.checkCancellation()
                let drawers: [Drawer]
                if rebuild {
                    drawers = try await estate.activeDrawersAfter(id: cursor, limit: 256)
                    guard let last = drawers.last else { break }
                    cursor = last.id
                    guard start + drawers.count <= maxSources else { throw CancellationError() }
                } else {
                    guard start < ids.count else { break }
                    drawers = try await estate.getDrawers(ids: Array(ids[start..<min(start + 256, ids.count)]))
                }
                let pageCount = rebuild ? drawers.count : min(256, ids.count - start)
                let candidates = drawers.filter {
                    let tier = ($0.adjectiveBitmap >> 6) & 0x3f
                    return $0.tombstonedAt == nil && ($0.adjectiveBitmap & 0x3f) <= 3 && (tier == 0 || tier == 16)
                }
                // A fold or a rebuild admits no CorpusKit-tombstoned source. A removal
                // subtracts the contributions it is given whatever their tombstone state,
                // because the lane holds them from before the tombstone.
                var tombstoned: Set<String> = []
                if !removing {
                    tombstoned = try await liveContentFilter(for: handle).removed(among: Set(candidates.map(\.id)))
                }
                let eligible = tombstoned.isEmpty ? candidates : candidates.filter { !tombstoned.contains($0.id) }
                let contributions = try await vectors.centroidContributions(itemIDs: eligible.map(\.id))
                var plans: [(drawer: Drawer, cv: String, lanes: [String: [CentroidVectorContribution]], ancestors: [LocusKit.Node])] = []
                // Each drawer's rows, grouped once per page in their read order
                // (filtering the whole page per drawer was quadratic in the page).
                let rowsByItem = Dictionary(grouping: contributions, by: \.itemID)
                for drawer in eligible {
                    let cv = SpanContentVersion.fnv1a64(drawer.content)
                    let rows = (rowsByItem[drawer.id] ?? []).filter { $0.contentVersion == nil || $0.contentVersion == cv }
                    let lanes = Dictionary(grouping: rows, by: \.spaceID)
                    var ancestors: [LocusKit.Node] = [], parent = UUID(uuidString: drawer.parentNodeId)
                    var seen: Set<UUID> = []
                    while let id = parent, seen.insert(id).inserted {
                        let node: LocusKit.Node?
                        if let cached = nodeCache[id] { node = cached } else {
                            node = try await estate.nodeStore.getNode(id: id); nodeCache[id] = node
                        }
                        guard let node, !node.isTombstoned else { break }
                        if node.depth > 0 { ancestors.append(node) }; parent = node.parentId
                    }
                    plans.append((drawer, cv, lanes, ancestors))
                }
                // Exactly the (source, lane) pairs the fold loop below writes:
                // each ancestor container x each lane of each selected drawer.
                var pairs: [(sourceID: String, laneKey: String)] = []
                for plan in plans {
                    for (space, lane) in plan.lanes {
                        guard let first = lane.first, !Self.laneOutsideScopedBasis(first, ancestors: plan.ancestors) else { continue }
                        for node in plan.ancestors { pairs.append((plan.drawer.id, laneKey(node, space))) }
                    }
                }
                if !rebuild {
                    for (id, bytes) in try await checkpoints.payloadsByID(stream: Self.centroidStream, ids: unrequested(pairs.map(\.laneKey))) {
                        let row = try? JSONDecoder().decode(LaneCentroidCheckpoint.self, from: bytes)
                        var serving: Int64?
                        if let row {
                            if servingGenerations[row.modelID] == nil {
                                servingGenerations[row.modelID] = try await vectors.servingGeneration(for: row.modelID)
                            }
                            serving = servingGenerations[row.modelID]
                        }
                        admit(id.rawValue, bytes, row: row, serving: serving)
                    }
                }
                if keyed {
                    // A fresh source's member rows, by key, in the lanes that hold
                    // anything: normally none, so this read is usually empty.
                    let wanted = pairs.filter { states[$0.laneKey] != nil }
                    let laneOf = Dictionary(wanted.map { (LaneMemberRow.id(sourceID: $0.sourceID, laneKey: $0.laneKey), $0) },
                                            uniquingKeysWith: { first, _ in first })
                    for (id, bytes) in try await checkpoints.payloadsByID(stream: Self.memberStream,
                                                                          ids: laneOf.keys.sorted().map { JobID(rawValue: $0) }) {
                        guard let pair = laneOf[id.rawValue] else { continue }
                        settle(memberID: id.rawValue, sourceID: pair.sourceID, laneKey: pair.laneKey, bytes: bytes)
                    }
                }
                for (drawer, cv, lanes, ancestors) in plans {
                    for (space, lane) in lanes {
                        guard let first = lane.first else { continue }
                        if Self.laneOutsideScopedBasis(first, ancestors: ancestors) { continue }
                        let input = lane.map(\.coefficients)
                        // Both revisions depend on the source and lane only, so
                        // they are taken once here, not once per ancestor.
                        let identity = Self.coefficientIdentityBytes(input)
                        let sourceRevision = CorpusContentDigest.digest(
                            Array((drawer.id + "|" + drawer.parentNodeId + "|" + cv + "|").utf8) + identity)
                        let valueRevision = CorpusContentDigest.digest(identity)
                        let token = first.contentVersion == nil ? nil : "\(drawer.id):\(drawer.parentNodeId):\(cv):\(lane.count)"
                        for node in ancestors {
                            let key = laneKey(node, space)
                            // A lane with no live state restarts under the next incarnation.
                            var state = states[key] ?? LaneCentroidCheckpoint(nodeID: node.id.uuidString.lowercased(), modelID: first.modelID,
                                modelVersion: first.modelVersion, generation: first.generation,
                                incarnation: (previous[key]?.row?.incarnation ?? -1) + 1,
                                accumulator: .init(spaceID: space, dimension: first.coefficients.count), arctic: SourceSetDigest())
                            guard let contribution = try state.accumulator.add(sourceID: drawer.id, spaceID: space,
                                revision: sourceRevision, vectors: input,
                                valueRevision: valueRevision) else { continue }
                            if let token { state.arctic.insert(token) }
                            memberWrites[LaneMemberRow.id(sourceID: drawer.id, laneKey: key)] =
                                LaneMemberRow(incarnation: state.incarnation, contribution: contribution, arcticToken: token)
                            states[key] = state; touched.insert(key)
                        }
                    }
                }
                if rebuild && memberWrites.count >= Self.rebuildMemberCommitSize {
                    try await commitMemberRows(&memberWrites, checkpoints: checkpoints, encoder: encoder, stamp: stamp)
                }
                let done = start + pageCount
                if rebuild, let observer = centroidRebuildProgressObservers[handle],
                   done / Self.rebuildProgressInterval != start / Self.rebuildProgressInterval {
                    observer(CentroidRebuildProgress(done: done, total: max(progressTotal, done)))
                    reported = done
                }
                start = done
            }
            // The closing report, unless the last page's report already said it.
            if rebuild, reported != start || start == 0,
               let observer = centroidRebuildProgressObservers[handle] {
                observer(CentroidRebuildProgress(done: start, total: start))
            }
        }
        if states.values.contains(where: { $0.accumulator.needsRebuild }) { owesRebuild = true }

        var writes: [QueueCheckpointWrite] = []
        var legacyKeys: Set<String> = []
        // Container vectors the fold publishes, written in one transaction
        // before the checkpoint commit (a revision a checkpoint names must
        // already have its vector), and the ones they replace, deleted in one
        // transaction after it. The vectors and the checkpoints live in
        // different stores, so they cannot share one commit: a fold costs
        // three commits whatever the number of containers it touches.
        var vectorUpserts: [ContainerVectorWrite] = []
        var staleVectors: [ContainerVectorWrite] = []
        var published = 0, withheld = 0, retired = 0
        for key in touched.sorted() {
            let old = previous[key]
            guard let state = states[key], state.accumulator.sourceCount > 0 else {
                guard let old else { continue }
                if let oldRow = old.row {
                    // The lane restarts empty under the next incarnation: every
                    // member row it had is inert from here.
                    let empty = LaneCentroidCheckpoint(nodeID: oldRow.nodeID, modelID: oldRow.modelID,
                        modelVersion: oldRow.modelVersion, generation: oldRow.generation,
                        incarnation: oldRow.incarnation + 1,
                        accumulator: .init(spaceID: oldRow.accumulator.spaceID, dimension: oldRow.accumulator.sum.count),
                        arctic: SourceSetDigest())
                    let bytes = try encoder.encode(empty)
                    centroidCheckpointBytesWritten += bytes.count
                    writes.append(.init(id: JobID(rawValue: key), stream: Self.centroidStream,
                                        precondition: .payload(old.bytes), payload: bytes))
                    staleVectors.append(.delete(nodeID: oldRow.nodeID, spanModelID: oldRow.modelID,
                        spanGeneration: oldRow.generation, revision: oldRow.revision))
                    try await planLegacyArctic(oldRow, publish: false, arcticModel: arcticModel, checkpoints: checkpoints,
                        writes: &writes, keys: &legacyKeys, upserts: &vectorUpserts, stale: &staleVectors)
                } else {
                    // An older-format row with nothing to fold into it: no member
                    // row of this format names it, so the row is deleted.
                    writes.append(.init(id: JobID(rawValue: key), stream: Self.centroidStream,
                                        precondition: .payload(old.bytes), payload: nil))
                }
                retired += 1
                continue
            }
            if state.accumulator.publishable {
                vectorUpserts.append(.upsert(nodeID: state.nodeID, spanModelID: state.modelID,
                    spanGeneration: state.generation, revision: state.revision, modelVersion: state.modelVersion,
                    coefficients: state.accumulator.mean))
                published += 1
            } else { withheld += 1 }
            let bytes = try encoder.encode(state)
            centroidCheckpointBytesWritten += bytes.count
            writes.append(.init(id: JobID(rawValue: key), stream: Self.centroidStream,
                                precondition: .payload(old?.bytes), payload: bytes))
            if let oldRow = old?.row, oldRow.revision != state.revision || !state.accumulator.publishable {
                staleVectors.append(.delete(nodeID: oldRow.nodeID, spanModelID: oldRow.modelID,
                    spanGeneration: oldRow.generation, revision: oldRow.revision))
            }
            try await planLegacyArctic(state, publish: true, arcticModel: arcticModel, checkpoints: checkpoints,
                writes: &writes, keys: &legacyKeys, upserts: &vectorUpserts, stale: &staleVectors)
        }
        for (id, row) in memberWrites.sorted(by: { $0.key < $1.key }) {
            let payload = try row.map { try encoder.encode($0) }
            centroidCheckpointBytesWritten += payload?.count ?? 0
            writes.append(.init(id: JobID(rawValue: id), stream: Self.memberStream, payload: payload))
        }
        try await vectors.writeContainerVectors(vectorUpserts, now: now)
        // A lost fenced commit throws `CancellationError`; callers that run
        // after a committed canonical write retry on it (see
        // `foldDerivedSourceMutation` and `foldCapturedDrawerCentroids`). The test seam loses the commit the
        // same way, before any checkpoint row is written.
        if centroidCommitLossesForTests > 0 {
            centroidCommitLossesForTests -= 1
            throw CancellationError()
        }
        guard try await checkpoints.commit(writes, stamp: stamp) else { throw CancellationError() }
        try await vectors.writeContainerVectors(staleVectors, now: now)
        if rebuild {
            var legacyDeletes: [ContainerVectorWrite] = []
            for bytes in try await checkpoints.payloads(stream: Self.centroidStream) {
                guard let legacy = try? JSONDecoder().decode(ContainerCheckpoint.self, from: bytes),
                      !states.values.contains(where: { $0.nodeID == legacy.nodeID && $0.modelID == legacy.modelID
                          && $0.generation == legacy.spanGeneration && $0.accumulator.publishable && $0.arctic.count > 0 }) else { continue }
                _ = try await checkpoints.delete(id: Self.centroidID(legacy.nodeID), stream: Self.centroidStream)
                legacyDeletes.append(.delete(nodeID: legacy.nodeID, spanModelID: legacy.modelID,
                    spanGeneration: legacy.spanGeneration, revision: legacy.revision))
                retired += 1
            }
            try await vectors.writeContainerVectors(legacyDeletes, now: now)
        }
        if owesRebuild { try await markContainerCentroidsDirty(handle, now: now) }
        let model = arcticModel ?? "all-serving-lanes"
        return .init(published: published, withheld: withheld, retired: retired, modelID: model,
                     spanGeneration: try await vectors.servingGeneration(for: model))
    }

    /// Commit and clear pending member rows ahead of their lane rows (rebuild only).
    private func commitMemberRows(_ rows: inout [String: LaneMemberRow?], checkpoints: QueueCheckpointStore,
                                  encoder: JSONEncoder, stamp: HLC) async throws {
        var writes: [QueueCheckpointWrite] = []
        for (id, row) in rows.sorted(by: { $0.key < $1.key }) {
            let payload = try row.map { try encoder.encode($0) }
            centroidCheckpointBytesWritten += payload?.count ?? 0
            writes.append(.init(id: JobID(rawValue: id), stream: Self.memberStream, payload: payload))
        }
        guard try await checkpoints.commit(writes, stamp: stamp) else { throw CancellationError() }
        rows.removeAll(keepingCapacity: true)
    }

    /// Plan the legacy Arctic container checkpoint (keyed by bare node id) for
    /// an Arctic lane: its write joins the fold's checkpoint commit, its
    /// vector joins the fold's vector upserts, and the vector it replaces
    /// joins the deletes made after the commit. `publish` false, or a lane below the privacy
    /// floor, removes the checkpoint; a lane of another model, or one holding
    /// no Arctic token, plans nothing. One checkpoint per node per commit.
    private func planLegacyArctic(_ state: LaneCentroidCheckpoint, publish: Bool, arcticModel: String?,
                                  checkpoints: QueueCheckpointStore,
                                  writes: inout [QueueCheckpointWrite], keys: inout Set<String>,
                                  upserts: inout [ContainerVectorWrite], stale: inout [ContainerVectorWrite]) async throws {
        guard state.modelID == arcticModel, state.arctic.count > 0 else { return }
        let key = Self.centroidID(state.nodeID)
        guard keys.insert(key.rawValue).inserted else { return }
        let old = try await checkpoints.read(id: key, stream: Self.centroidStream)
        let previous = old.flatMap { try? JSONDecoder().decode(ContainerCheckpoint.self, from: $0) }
        guard publish && state.accumulator.publishable else {
            guard let old, let previous else { return }
            writes.append(.init(id: key, stream: Self.centroidStream, precondition: .payload(old), payload: nil))
            stale.append(.delete(nodeID: previous.nodeID, spanModelID: previous.modelID,
                spanGeneration: previous.spanGeneration, revision: previous.revision))
            return
        }
        let revision = state.arcticRevision
        let record = ContainerCheckpoint(nodeID: state.nodeID, modelID: state.modelID,
            spanGeneration: state.generation, revision: revision, sum: state.accumulator.sum,
            spanCount: state.accumulator.count, distinctSourceCount: state.accumulator.sourceCount)
        upserts.append(.upsert(nodeID: state.nodeID, spanModelID: state.modelID,
            spanGeneration: state.generation, revision: revision, modelVersion: state.modelVersion,
            coefficients: state.accumulator.mean))
        writes.append(.init(id: key, stream: Self.centroidStream, precondition: .payload(old),
                            payload: try JSONEncoder().encode(record)))
        if let previous, previous.revision != revision || previous.spanGeneration != state.generation || previous.modelID != state.modelID {
            stale.append(.delete(nodeID: previous.nodeID, spanModelID: previous.modelID,
                spanGeneration: previous.spanGeneration, revision: previous.revision))
        }
    }
}
