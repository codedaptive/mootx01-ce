import EngramLib
import Foundation
import QueueKit
import SubstrateTypes
import MootProductIdentity
import LocusKit
import OSLog
import SubstrateML

extension GeniusLocusKit {

    // MARK: One container

    /// Score one container against its roster and write the flags that
    /// flipped. `whole` rescores from nothing and replaces the roster;
    /// otherwise the pass is a reconcile: members gone from the container
    /// are removed from the sums (their content still present unless
    /// expunged), members new to it are added, and only when a removed
    /// member's old content cannot be recovered is the container rescored
    /// whole. The pairwise work runs in a detached task so the kit actor
    /// keeps answering verbs while it computes; only the writes come back
    /// to the actor. Returns the count of drawers whose bit 26 changed.
    func scoreContainer(estate: LocusKit.Estate, checkpoints: QueueCheckpointStore,
                                container: AnomalyContainer, threshold: Float32,
                                whole: Bool, now: Date) async throws -> Int {
        var changed = 0
        // Sensitivity cohort gate:
        // restricted/secret drawers are EXCLUDED from the cohesion
        // cohort entirely — they neither receive bit 26 nor influence
        // any other drawer's score. Including them let a caller without
        // a sensitivity grant plant visible probe rows and read
        // anomalous_filter results to observe lexical similarity to
        // hidden content. Excluded rows also get any stale bit 26
        // cleared, matching the small-container path's flag hygiene.
        let allDrawers = try await estate.drawersIn(containerNodeId: container.nodeId)
        var drawers: [Drawer] = []
        for drawer in allDrawers {
            // Adjective sensitivity: the field the read-side containment gate
            // enforces, so the cohort excludes exactly what an ungranted
            // caller cannot read (the provenance sensitivity is a separate
            // field capture does not set from the frame).
            if drawer.adjectiveSensitivity == .restricted || drawer.adjectiveSensitivity == .secret {
                if drawer.isAnomalous {
                    changed += try await estate.setAnomalousFlag(
                        drawerId: drawer.id, anomalous: false, now: now)
                }
            } else {
                drawers.append(drawer)
            }
        }
        // Members are visited in id order so the roster's entry order, and
        // therefore its row bytes, are deterministic.
        drawers.sort { $0.id.lowercased() < $1.id.lowercased() }

        let (rosterData, existing) = try await readRoster(checkpoints, containerNodeId: container.nodeId)
        // A container with no drawers and no row was retired by a re-bin
        // after it joined the owed set: nothing to score, and no row is
        // written for a node the tree no longer holds.
        if allDrawers.isEmpty && existing == nil { return changed }
        var row = existing ?? AnomalySweepRosterRow(container: container.nodeId.lowercased(), wing: container.wing,
                                                     room: container.room, dirty: true, roster: CohesionRoster())

        // The reconcile plan against the stored roster.
        let live: [(id: String, digest: String, content: String)] = drawers.map {
            ($0.id.lowercased(), Self.anomalyContentDigest($0.content), $0.content)
        }
        let liveDigest = Dictionary(uniqueKeysWithValues: live.map { ($0.id, $0.digest) })
        var removed: [(id: String, digest: String)] = []
        var kept = Set<String>()
        for entry in row.roster.entries {
            if liveDigest[entry.id] == entry.digest { kept.insert(entry.id) } else { removed.append((entry.id, entry.digest)) }
        }
        // Old content for the removed members: a tombstoned drawer still
        // carries its content; an expunged one (zeroed) or one whose
        // digest moved cannot be subtracted exactly, so the container is
        // rescored whole.
        var removedContent: [String: String] = [:]
        var rescoreWhole = whole || existing == nil
        if !rescoreWhole && !removed.isEmpty {
            let olds = try await estate.getDrawers(ids: removed.map(\.id))
            let byId = Dictionary(uniqueKeysWithValues: olds.map { ($0.id.lowercased(), $0) })
            for (id, digest) in removed {
                if let old = byId[id], Self.anomalyContentDigest(old.content) == digest {
                    removedContent[id] = old.content
                } else {
                    rescoreWhole = true
                    break
                }
            }
        }

        let startRoster = rescoreWhole ? CohesionRoster() : row.roster
        let keptIds = rescoreWhole ? Set<String>() : kept
        let plan = (live: live, removed: removed, removedContent: removedContent, start: startRoster, kept: keptIds)
        let minimum = GeniusLocusKit.anomalySweepMinRoomSize
        let (roster, flags): (CohesionRoster, [String: Bool]) = await Task.detached(priority: .utility) {
            var roster = plan.start
            var shingles: [String: Set<String>] = [:]
            for member in plan.live { shingles[member.id] = ShingleSimilarity.shingles(member.content) }
            // Remove: the old content against every entry still in the roster.
            for (id, _) in plan.removed {
                let old = ShingleSimilarity.shingles(plan.removedContent[id] ?? "")
                let sims = roster.entries.filter { $0.id != id }.map {
                    CohesionRoster.quantise(ShingleSimilarity.similarity(old, shingles[$0.id] ?? []))
                }
                roster.remove(id: id, similarities: sims)
            }
            // Add: every live member the roster does not hold, in id order.
            for member in plan.live where !plan.kept.contains(member.id) {
                let mine = shingles[member.id] ?? []
                let sims = roster.entries.map {
                    CohesionRoster.quantise(ShingleSimilarity.similarity(mine, shingles[$0.id] ?? []))
                }
                roster.add(id: member.id, digest: member.digest, similarities: sims)
            }
            let flags = Dictionary(uniqueKeysWithValues:
                roster.flags(threshold: threshold, minimumSize: minimum).map { ($0.id, $0.anomalous) })
            return (roster, flags)
        }.value

        for drawer in drawers {
            let shouldBeAnomalous = flags[drawer.id.lowercased()] ?? false
            guard drawer.isAnomalous != shouldBeAnomalous else { continue }
            changed += try await estate.setAnomalousFlag(
                drawerId: drawer.id, anomalous: shouldBeAnomalous, now: now)
        }
        row.roster = roster
        row.dirty = false
        try await writeRoster(checkpoints, expected: rosterData, row: row, now: now)
        return changed
    }
}
