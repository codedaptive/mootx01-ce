
import Foundation
import LocusKit
import SynapseKit
import SubstrateML

internal extension GeniusLocusKit {

    /// The single retrieval pass shared by every lexical contradiction surface:
    /// probe sampling, two base candidate lanes, and an optional preference-gated
    /// chest-mates contribution. All lanes share canonical-pair deduplication.
    /// Runs ONCE per caller; the tiered search's tier-2 and tier-3 lanes consume
    /// this one pass, never separate passes over the estate.
    func contradictionCandidatePairs(
        in handle: EstateHandle,
        modelID: String,
        probeLimit: Int,
        proximityThreshold: Int
    ) async throws -> ContradictionCandidateSet {
        let estate = try estate(for: handle)
        guard let vectorStore = registeredVectorStore(for: handle) else {
            return ContradictionCandidateSet(
                vectorStoreAvailable: false, probeIDs: [], pairs: [])
        }

        // Probe sample: the NEWEST vector-indexed item IDs (filed_at
        // descending, distinct). Recency-first is what makes a bounded
        // sweep converge: new memories are the ones that need screening
        // against the existing estate, so a probe_limit window always
        // contains the latest captures — an ascending-item_id window is a
        // UUID lottery that new Drawer IDs almost never
        // entered on a large estate. Neighbours may be ANY age (findNearest
        // searches the whole lane), so new-vs-old conflicts are found from
        // the new side. Every lane is keyed by drawer ID: Lane 1 mines the
        // caller's `modelID` rows and Lane 2 the corpus lane under the corpus's
        // own modelID. A CorpusKit-tombstoned drawer is neither a probe nor a
        // Lane 1 neighbour (`LiveContentFilter`).
        let live = liveContentFilter(for: handle)
        let probeIDs = try await live.live(vectorStore.recentItemIDs(limit: probeLimit))
        guard !probeIDs.isEmpty else {
            return ContradictionCandidateSet(
                vectorStoreAvailable: true, probeIDs: [], pairs: [])
        }

        // kNN candidate mining, canonical-pair deduplicated.
        //
        // Lane 1 — drawer-keyed rows under the caller's `modelID`. Rows
        // whose item is not in this lane fail `getVector` and fall through.
        var candidatePairs: [(a: String, b: String)] = []
        var seenPairs: Set<String> = []
        for probeID in probeIDs {
            guard let probeEngram = try? await vectorStore.getVector(
                itemID: probeID, modelID: modelID) else { continue }
            guard let matches = try? await live.nearest(
                in: vectorStore, probe: probeEngram, modelID: modelID, limit: 5) else { continue }
            for match in matches {
                guard match.itemID != probeID,
                      match.distance <= proximityThreshold else { continue }
                let key = Self.pairKey(probeID, match.itemID)
                guard seenPairs.insert(key).inserted else { continue }
                candidatePairs.append((min(probeID, match.itemID),
                                       max(probeID, match.itemID)))
            }
        }

        // Lane 2 — the corpus provider's drawer-keyed rows. Candidates come
        // from the corpus's persistent BM25 inverted index, not vectors (see
        // `huntBM25CandidateK`). `seenPairs` keys on drawer IDs, so both lanes
        // dedupe together.
        if let corpus = corpusKits[handle] {
            // Vector item IDs ARE Drawer IDs — the probe
            // IDs are the probe Drawers directly.
            let probeDrawerIDs = Array(Set(probeIDs))
            // Hydrate probe drawers for their content — the BM25 query text.
            var probeDrawers: [Drawer] = []
            if !probeDrawerIDs.isEmpty {
                probeDrawers = try await estate.hydrateBodies(ids: probeDrawerIDs)
            }
            for probeDrawer in probeDrawers where !probeDrawer.content.isEmpty {
                let query = String(probeDrawer.content.prefix(Self.huntBM25QueryCharLimit))
                guard let hits = try? await corpus.bm25TopKBySource(
                    query: query, limit: Self.huntBM25CandidateK)
                else { continue }
                for hit in hits where hit.sourceID != probeDrawer.id {
                    let key = Self.pairKey(probeDrawer.id, hit.sourceID)
                    guard seenPairs.insert(key).inserted else { continue }
                    candidatePairs.append((min(probeDrawer.id, hit.sourceID),
                                           max(probeDrawer.id, hit.sourceID)))
                }
            }
        }

        // Lane 3 — chest-mates (ADR-027 D2), behind the estate preference
        // `chest_contradiction_candidates` (default off). Each probe drawer is
        // paired with every live drawer of its own container: two drawers in
        // one chest already share content, which is where value divergence
        // and negation sit. Bounded at the chest capacity per probe; the
        // canonical-pair deduplication above applies unchanged.
        if try await provisionedPreference(.chestContradictionCandidates, for: handle) == .on {
            let probeDrawers = try await estate.getDrawers(ids: Array(Set(probeIDs)))
            var seenContainers: Set<String> = []
            for probe in probeDrawers where seenContainers.insert(probe.parentNodeId).inserted {
                let mates = try await estate.drawersIn(containerNodeId: probe.parentNodeId)
                // Every probe in this container pairs with every mate; probes
                // sharing a container are covered by the one read.
                let probesHere = probeDrawers.filter { $0.parentNodeId == probe.parentNodeId }
                for p in probesHere {
                    for mate in mates where mate.id != p.id {
                        let key = Self.pairKey(p.id, mate.id)
                        guard seenPairs.insert(key).inserted else { continue }
                        candidatePairs.append((min(p.id, mate.id), max(p.id, mate.id)))
                    }
                }
            }
        }
        return ContradictionCandidateSet(
            vectorStoreAvailable: true, probeIDs: probeIDs, pairs: candidatePairs)
    }
}
