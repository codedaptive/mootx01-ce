import Foundation
import GeniusLocusKit
import LocusKit

// DrawerMapping.export, the estate-to-IR projection under the data-movement privacy tiers.
// Over 150 lines: it keeps factPassesTierRules, the private fact-tier check only export uses.
extension DrawerMapping {

    /// Read an estate's drawers and outgoing `.references` tunnels and
    /// project each drawer to a `NoteIR`, enforcing the data-movement privacy
    /// tiers and counting what they excluded.
    ///
    /// Drawers are recalled using the `scope` parameter's filter chain plus
    /// an explicit `.sensitivityAtMost(.secret)` filter. The explicit filter
    /// suppresses the recall evaluator's implicit `.sensitivityAtMost(.elevated)`
    /// default and raises the ceiling to secret so all tiers are visible here.
    /// This makes secret/private exclusions countable: the tier rules are then
    /// enforced by partition — secret is always excluded, restricted is excluded
    /// unless `scope.includesPrivateTier`, and each drawer exclusion is counted.
    /// Each anchored KG fact then passes the same tier rules on its own tier
    /// (and, under `.exportable`, must itself be exportable); facts that fail
    /// are dropped and not counted.
    ///
    /// Tunnels are read per wing; only `.references` edges originating at an
    /// included drawer become wikilinks (Vault import/export (a)/(d)).
    ///
    /// - Parameters:
    ///   - kit: the open `GeniusLocusKit` instance.
    ///   - handle: the estate handle.
    ///   - now: the caller's instant; both recall frames run at it. No clock is
    ///     read inside.
    ///   - scope: which drawers to include. Defaults to `.exportable`
    ///     — only explicitly-exportable drawers; broader scopes are
    ///     explicit opt-ins so a default export never writes private/non-exportable rows.
    public func export(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        now: Date,
        scope: VaultExportScope = .exportable
    ) async throws -> ExportProjection {
        // Explicit limit: the GLK convenience overload caps at 50, but export is a
        // pure filter scan that wants every believed drawer in stable order. The
        // limit is 10_000_000, in practice every drawer; RecallDirector computes
        // `frontierK = min(max(limit * 4, 64), 256)` with a saturating multiply.
        let recalled = try await kit.recall(
            handle,
            RecallFrame(
                filterChain: scope.filterChain + [.sensitivityAtMost(.secret)],
                hydrationLevel: .full,
                limit: 10_000_000
            ),
            now: now
        )

        // An empty filtered recall is ambiguous: the estate may be empty, the scope
        // may have excluded everything, or every row may be corrupt (scan resilience
        // skips rows with bad timestamps). Step 1: a raw COUNT(*) of 0 means the
        // estate is genuinely empty. Step 2: an unfiltered probe that also returns
        // nothing, with rows present, means every row is unreadable, so the export
        // fails loud; a 0-note vault would be silent data loss. An unfiltered hit
        // means the scope legitimately excluded everything.
        if recalled.isEmpty {
            let rawDrawerCount = try await kit.countDrawerRows(handle)
            if rawDrawerCount > 0 {
                // Unfiltered probe: structured hydration and limit 1 read no blobs,
                // so it stays cheap on a large estate.
                let unfilteredProbe = try await kit.recall(
                    handle,
                    RecallFrame(
                        filterChain: [],
                        hydrationLevel: .structured,
                        limit: 1
                    ),
                    now: now
                )
                if unfilteredProbe.isEmpty {
                    // Rows exist but none decode (poison timestamps or other decode failures).
                    throw VaultKitError.exportBrickedEstate(
                        drawerCount: rawDrawerCount,
                        reason: "recall returned 0 drawers even without scope filters, but storage contains \(rawDrawerCount) drawer rows — likely corrupt timestamps in the drawers table. Run a repair before exporting."
                    )
                }
            }
        }

        // Wing and room live on the node tree, not on Drawer: resolve them in one batch.
        let allNodeNames = try await kit.resolveNodeNames(
            handle, parentNodeIds: recalled.map(\.parentNodeId))

        // Tier partition. The 4→3 mapping (Normal → normal+elevated, Private →
        // restricted, Secret → secret) is defined by AdjectiveSensitivity in LocusKit.
        var drawers: [Drawer] = []
        var excludedSecret = 0
        var excludedPrivate = 0
        for drawer in recalled {
            // AI_Charter_Hint drawers are normal drawers and export like any other.
            let tier = drawer.adjectiveSensitivity
            if tier.isExcludedFromBulk {
                // Secret never rides bulk channels, under any scope.
                excludedSecret += 1
            } else if tier.requiresOwnerKeyForBulk && !scope.includesPrivateTier {
                // Private tier rides bulk only under the explicit opt-in scope.
                excludedPrivate += 1
            } else {
                drawers.append(drawer)
            }
        }

        // Fetch tunnels once per distinct source wing, not once per drawer.
        // The private-scope opt-in (`includesPrivateTier`) also carries tunnels
        // to restricted drawers, so the vault keeps its links. Default
        // scopes keep the Normal-tier ceiling; secret-tier edges never export,
        // enforced inside the LocusKit gate as for drawers.
        var tunnelsByWing: [String: [Tunnel]] = [:]
        let resolvedWings = Set(drawers.compactMap { allNodeNames[$0.parentNodeId]?.wing })
        for wing in resolvedWings {
            tunnelsByWing[wing] = try await kit.recallTunnels(
                handle, wing: wing, includingRestricted: scope.includesPrivateTier)
        }

        // Query all KG facts once and group by sourceDrawerID, so each drawer's tags
        // and kind are rebuilt without an N-per-drawer round trip. A fact is dropped
        // when its drawer was excluded (the included-ID set comes from the
        // post-partition `drawers` array), or when the fact itself fails the tier
        // rules its drawer passed: its tier comes from its own bitmap, because a fact
        // can be filed stricter than its drawer (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
        // Floor). Dropped facts are not counted.
        let includedDrawerIDs = Set(drawers.map(\.id))
        let allKGFacts = try await kit.recallKGFacts(handle)
        var kgFactsByDrawerID: [String: [KGFact]] = [:]
        for fact in allKGFacts {
            // Facts with an empty sourceDrawerID are estate-level (no anchor);
            // the export path does not use them, so they are dropped silently.
            guard !fact.sourceDrawerID.isEmpty,
                  includedDrawerIDs.contains(fact.sourceDrawerID),
                  Self.factPassesTierRules(fact, scope: scope) else { continue }
            kgFactsByDrawerID[fact.sourceDrawerID, default: []].append(fact)
        }

        let notes = drawers.map { drawer in
            let names = allNodeNames[drawer.parentNodeId] ?? (wing: "", room: "")
            let outgoing = (tunnelsByWing[names.wing] ?? []).filter {
                $0.sourceDrawerId == drawer.id && $0.kind == .references
            }
            let drawerFacts = kgFactsByDrawerID[drawer.id] ?? []
            return Self.noteIR(from: drawer, wing: names.wing, room: names.room, references: outgoing, kgFacts: drawerFacts)
        }
        return ExportProjection(
            notes: notes,
            excludedSecretTier: excludedSecret,
            excludedPrivateTier: excludedPrivate,
            drawerIDByLineage: Dictionary(drawers.map { ($0.lineageID, $0.id) }, uniquingKeysWith: { first, _ in first })
        )
    }

    /// Whether an anchored fact may ride an export under `scope`, judged by the
    /// fact's own tier and exportability with the drawer partition's predicates.
    /// The Rust port checks the same three rules in the same order.
    private static func factPassesTierRules(_ fact: KGFact, scope: VaultExportScope) -> Bool {
        let factTier = fact.adjectiveSensitivity
        // Secret never rides bulk channels, under any scope.
        if factTier.isExcludedFromBulk { return false }
        // Private tier rides bulk only under the explicit opt-in scope.
        if factTier.requiresOwnerKeyForBulk && !scope.includesPrivateTier { return false }
        // `.exportable`'s chain admits only exportable drawers, so a fact must be
        // exportable too.
        return scope != .exportable || fact.exportability == .public_
    }
}
