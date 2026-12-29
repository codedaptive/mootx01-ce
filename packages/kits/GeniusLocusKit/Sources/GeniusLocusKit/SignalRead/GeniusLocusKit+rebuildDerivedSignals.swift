// Over 150 lines: rebuildDerivedSignals(handle:sourceIDs:wingID:lanes:topicsNow:lexiconBuildLimit:now:) is one function; splitting its body would be a logic change.

import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit

/// The cause text of a failed build.
private func owedCause(_ error: any Error) -> String { String(describing: error) }

extension GeniusLocusKit {
    /// Import tails pass their actual source IDs; manual reindex passes an
    /// optional wing. An explicit empty source list never widens to the estate.
    /// `lexiconBuildLimit` caps the wing lexicons built in this call: a touched
    /// wing past it is reported owed as `deferredToDrain` instead of built
    /// (nil builds every touched wing, as a manual reindex does). A reindex
    /// never builds a wing whose lexicon is already current; it is reported in
    /// `currentLexiconWings`. An import tail (a limit given) skips that test:
    /// the import wrote into every wing it touches.
    public func rebuildDerivedSignals(handle: EstateHandle, sourceIDs: [String]? = nil,
        wingID: String? = nil, lanes: [String] = ["lsa", "lexicon"],
        topicsNow: Bool = false, lexiconBuildLimit: Int? = nil,
        now: Date) async throws -> DerivedSignalRebuildReport {
        try requireMounted(handle, verb: "rebuildDerivedSignals")
        guard let corpus = corpusKits[handle] else {
            var unavailable = DerivedSignalRebuildReport()
            unavailable.completed = (sourceIDs?.isEmpty ?? true) && wingID == nil
            return unavailable
        }
        let requested = Set(lanes)
        guard requested.isSubset(of: ["all", "dense", "lsa", "lexicon", "topic", "topics"]) else {
            throw ScopedLSAError.invalidWingID
        }
        let resources = await corpus.scopedLSAResources()
        let topicStore = RoomTopicStore(storage: resources.storage, vectorStore: resources.vectorStore)
        let lexiconStore = WingLexiconStore(storage: resources.storage)
        let wings = try await scopedLSAWings(handle)
        if let wingID, !wings.contains(where: { $0.id == wingID.lowercased() }) { throw ScopedLSAError.invalidWingID }
        var selectedSources = Set<String>()
        var report = DerivedSignalRebuildReport()
        let lsa = !requested.isDisjoint(with: ["all", "dense", "lsa"])
        let lexicon = !requested.isDisjoint(with: ["all", "lexicon"])
        // Derived signals are optional work after the caller's rows are
        // durable: a wing whose build is refused or fails is reported owed
        // with its cause and the loop continues. Only a failure to read the
        // estate itself (the wing list, a cohort) or cancellation ends the tail.
        var touchedWingIDs: [String] = []
        // An import tail names its sources, so the wings and rooms it touched
        // come from those sources' own node chains: one batched drawer read
        // and a few node reads, never a wing cohort per wing of the estate.
        var mapped: SourcesPlacement?
        if let sourceIDs { mapped = try await sourcesPlacement(handle, ids: sourceIDs) }
        // The currency skip belongs to reindex (`lexiconBuildLimit` nil). An
        // import tail wrote drawers into every wing it touches, so its wings'
        // membership has changed and none is current; asking would cost a
        // cohort read per wing to learn that.
        let importTail = lexiconBuildLimit != nil
        // Touched wings take the inline slots in wing-list order, chosen
        // without any read; a wing past the limit is owed to the drain.
        var inlineSlots = 0
        for wing in wings where wingID == nil || wing.id == wingID?.lowercased() {
            try Task.checkCancellation()
            if let mapped, !mapped.wings.contains(wing.id) { continue }
            report.touchedWings.append(wing.id)
            touchedWingIDs.append(wing.id)
            let pastLimit = lexicon && lexiconBuildLimit.map { inlineSlots >= $0 } == true
            if lexicon { inlineSlots += 1 }
            if pastLimit && !lsa && mapped != nil {
                report.owe(wing.id, lane: "lexicon", reason: "deferredToDrain")
                continue
            }
            let cohort = try await wingLexiconCohort(handle, wingID: wing.id, maxDocuments: 10_000_000)
            if mapped == nil { selectedSources.formUnion(cohort.map(\.id)) }
            if lsa {
                do {
                    let built = try await rebuildWingLSA(handle, wingID: wing.id, cohort: scopedLSADocuments(cohort),
                                                         now: now, maxDocuments: 10_000_000)
                    if built.completed { report.rebuiltWings.append(wing.id) }
                    else { report.owe(wing.id, lane: "lsa", reason: built.reason ?? "incomplete") }
                } catch let error where !(error is CancellationError) {
                    report.owe(wing.id, lane: "lsa", reason: owedCause(error))
                }
            }
            // The duty's own guard: a lexicon is built for 3 to
            // `wingLexiconBudget` admitted sources. A larger wing is skipped
            // and reported, as the census reports it (`budgetExceeded`), never
            // sent to a rebuild that refuses it.
            if lexicon && cohort.count > wingLexiconBudget {
                report.owe(wing.id, lane: "lexicon", reason: "budgetExceeded")
            } else if lexicon && cohort.count >= 3 {
                if pastLimit {
                    report.owe(wing.id, lane: "lexicon", reason: "deferredToDrain")
                    continue
                }
                if !importTail {
                    // The census's own currency test (`wingLexiconOwedWings`):
                    // the stored membership revision equals the revision of the
                    // cohort read above and the checkpoint is not dirty. The
                    // cohort is already in hand, so the test is one checkpoint
                    // read; a current wing skips the PPMI rebuild, which is the cost.
                    let revision = wingLexiconRevision(cohort, wingID: wing.id)
                    do {
                        if try await lexiconStore.isCurrent(wingID: wing.id, membershipRevision: revision) {
                            report.currentLexiconWings.append(wing.id)
                            continue
                        }
                    } catch let error where !(error is CancellationError) {
                        report.owe(wing.id, lane: "lexicon", reason: owedCause(error))
                        continue
                    }
                }
                do {
                    let built = try await rebuildWingLexicon(handle, wingID: wing.id, now: now,
                                                             maxDocuments: wingLexiconBudget)
                    if built.completed { report.lexiconWings.append(wing.id) }
                    else { report.owe(wing.id, lane: "lexicon", reason: built.reason ?? "incomplete") }
                } catch let error where !(error is CancellationError) {
                    report.owe(wing.id, lane: "lexicon", reason: owedCause(error))
                }
            }
        }
        // Rooms holding a selected source. An import names its sources, so
        // its rooms are the ones those sources sit in; a room of a touched
        // wing that holds none of them is unchanged. A rebuild with no source
        // list takes every room of the wings it walked. The size and selection
        // checks run on the admitted drawer rows before any source text is
        // read, so a room under three sources costs one indexed query.
        var rooms: [(id: String, name: String)]
        if let mapped {
            rooms = mapped.rooms.filter { touchedWingIDs.contains($0.value.wing) }
                .map { (id: $0.key, name: $0.value.name) }.sorted { $0.id < $1.id }
            selectedSources.formUnion(mapped.sources)
        } else {
            rooms = try await roomTopicRooms(handle, inWings: touchedWingIDs)
        }
        for room in rooms {
            try Task.checkCancellation()
            let eligible = try await roomTopicEligible(handle, roomID: room.id, maxDocuments: 10_000_000)
            guard eligible.count >= 3, eligible.contains(where: { selectedSources.contains($0.id) }) else { continue }
            let cohort = try await roomTopicDocuments(handle, eligible)
            guard cohort.count >= 3, cohort.contains(where: { selectedSources.contains($0.id) }) else { continue }
            if topicsNow || !requested.isDisjoint(with: ["topic", "topics"]) {
                do {
                    let built = try await rebuildRoomTopics(handle, roomID: room.id, now: now)
                    if built.completed { report.topicRooms.append(room.id) }
                    else {
                        report.owe(room.id, lane: "topics", reason: built.reason ?? "incomplete")
                        report.owedTopicRooms.append(room.id)
                    }
                } catch let error where !(error is CancellationError) {
                    report.owe(room.id, lane: "topics", reason: owedCause(error))
                    report.owedTopicRooms.append(room.id)
                }
            } else if try await topicStore.needsRebuild(roomID: room.id, currentDocuments: cohort) {
                report.owedTopicRooms.append(room.id)
            }
        }
        if lsa && sourceIDs == nil && wingID == nil && report.completed {
            try await ScopedLSAIndex(storage: resources.storage, vectorStore: resources.vectorStore).reclaimEstateLSA()
        }
        return report
    }
}
