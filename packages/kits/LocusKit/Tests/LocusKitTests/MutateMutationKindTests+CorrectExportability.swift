// MutateMutationKindTests+CorrectExportability.swift
// The correctExportability tests of MutateMutationKindTests, with the filter:exportable round trips.

import Testing
import SubstrateTypes
import Foundation
import PersistenceKit
@testable import LocusKit

extension MutateMutationKindTests {

    // MARK: - correctExportability: adjective bits 12–17

    /// Drain a RecallStream to a flat `[Drawer]` array for assertion.
    private func drainStream(_ stream: RecallStream) async -> [Drawer] {
        var rows: [Drawer] = []
        for await page in stream { rows.append(contentsOf: page.rows) }
        return rows
    }

    @Test(".correctExportability(.public_) writes public_ to adjective bits 12–17")
    func correctExportability_public_updatesAdjectiveBits() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate, content: "exportability target")
        // Default exportability is .private_ (raw 0).
        #expect(drawer.exportability == .private_, "captured drawers default to .private_")

        try await estate.mutate(rowID: drawer.id, kind: .correctExportability(.public_), now: TestInstant.now)

        let after = try await peek(estate, id: drawer.id)
        #expect(after.exportability == .public_,
                "exportability should be .public_ after correctExportability(.public_)")
        #expect(after.state == .active, "state must be unchanged after correctExportability")
    }

    @Test(".correctExportability(.private_) lowers a public drawer back to private")
    func correctExportability_private_lowersFromPublic() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate, content: "re-lower test")

        // Raise to public first.
        try await estate.mutate(rowID: drawer.id, kind: .correctExportability(.public_), now: TestInstant.now)
        #expect(try await peek(estate, id: drawer.id).exportability == .public_)

        // Lower back to private.
        try await estate.mutate(rowID: drawer.id, kind: .correctExportability(.private_), now: TestInstant.now)

        let after = try await peek(estate, id: drawer.id)
        #expect(after.exportability == .private_,
                "exportability should be .private_ after lowering from public")
    }

    @Test(".correctExportability does not disturb sensitivity or trust axes")
    func correctExportability_doesNotDisturbOtherAdjectiveAxes() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate)

        // Stage non-default values on the other two adjective axes.
        try await estate.mutate(rowID: drawer.id, kind: .correctSensitivity(.restricted), now: TestInstant.now)
        try await estate.mutate(rowID: drawer.id, kind: .correctTrust(.canonical), now: TestInstant.now)
        let staged = try await peek(estate, id: drawer.id)
        #expect(staged.adjectiveSensitivity == .restricted)
        #expect(staged.trust == .canonical)

        // Now mutate exportability — the other axes must survive unchanged.
        try await estate.mutate(rowID: drawer.id, kind: .correctExportability(.public_), now: TestInstant.now)

        let after = try await peek(estate, id: drawer.id)
        #expect(after.exportability == .public_, "exportability must be .public_")
        #expect(after.adjectiveSensitivity == .restricted, "sensitivity must be unchanged")
        #expect(after.trust == .canonical, "trust must be unchanged")
        #expect(after.state == .active, "state must be unchanged")
    }

    @Test(".correctExportability writes an audit row")
    func correctExportability_writesAuditRow() async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(in: estate)
        let before = try await estate._auditEventCount(rowID: drawer.id)

        try await estate.mutate(rowID: drawer.id, kind: .correctExportability(.public_), now: TestInstant.now)

        let after = try await estate._auditEventCount(rowID: drawer.id)
        #expect(after == before + 1, "correctExportability must append exactly one audit row")
    }

    @Test("capture born-public: CaptureFrame exportability=.public_ produces .public_ drawer")
    func capture_bornPublic_exportabilityPublic() async throws {
        let estate = try await makeEstate()
        let drawer = try await estate.capture(CaptureFrame(
            content: "born public",
            channel: .typed,
            room: "test-room",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "test-agent",
            embeddingModelID: "minilm-v6",
            exportability: .public_
        ), now: Date(timeIntervalSince1970: 1_700_000_000))
        #expect(drawer.exportability == .public_,
                "a drawer captured with exportability: .public_ should be born public")
    }

    @Test("filter:exportable returns public drawers, not private ones")
    func filterExportable_returnsPublicDrawersOnly() async throws {
        let estate = try await makeEstate()

        // Capture a private drawer and confirm it so it passes the default
        // confirmation filter — the test uses an explicit filter chain that
        // includes the confirmation axis.
        let privateDrawer = try await captureActive(in: estate, content: "private content")
        #expect(privateDrawer.exportability == .private_)
        try await estate.mutate(rowID: privateDrawer.id, kind: .confirm, now: TestInstant.now)

        // Capture a born-public drawer and confirm it.
        let publicDrawer = try await estate.capture(CaptureFrame(
            content: "public content",
            channel: .typed,
            room: "test-room",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "test-agent",
            embeddingModelID: "minilm-v6",
            exportability: .public_
        ), now: Date(timeIntervalSince1970: 1_700_000_000))
        #expect(publicDrawer.exportability == .public_)
        try await estate.mutate(rowID: publicDrawer.id, kind: .confirm, now: TestInstant.now)

        // Use an explicit filter chain that includes the required confirmation
        // and state axes so the BitmapEvaluator default-insertion does not
        // suppress results with an incompatible trust or provenance default.
        let chain: [Filter] = [
            .currentlyBelieve, .userConfirmed, .trustworthy,
            .sensitivityAtMost(.elevated), .exportable
        ]
        let rows = await drainStream(estate.recall(RecallFrame(filterChain: chain), now: TestInstant.now))
        let ids = rows.map(\.id)
        #expect(ids.contains(publicDrawer.id),
                "filter:exportable must include the public drawer")
        #expect(!ids.contains(privateDrawer.id),
                "filter:exportable must exclude the private drawer")
    }

    @Test("mutate to public → filter:exportable returns it; mutate back → no longer returned")
    func mutateToPublic_thenFilterExportable_roundtrip() async throws {
        let estate = try await makeEstate()

        // Capture a drawer (private by default) and confirm it so
        // the confirmation axis doesn't suppress it from recall.
        let drawer = try await captureActive(in: estate, content: "mutation roundtrip")
        #expect(drawer.exportability == .private_)
        try await estate.mutate(rowID: drawer.id, kind: .confirm, now: TestInstant.now)

        // Explicit filter chain to avoid default provenance filter suppressing results.
        let exportableChain: [Filter] = [
            .currentlyBelieve, .userConfirmed, .trustworthy,
            .sensitivityAtMost(.elevated), .exportable
        ]

        // Before mutation: filter:exportable must return empty (drawer is private).
        let emptyRows = await drainStream(estate.recall(RecallFrame(filterChain: exportableChain), now: TestInstant.now))
        #expect(emptyRows.isEmpty, "before mutation, filter:exportable must return empty")

        // Mutate to public.
        try await estate.mutate(rowID: drawer.id, kind: .correctExportability(.public_), now: TestInstant.now)

        // After mutation: filter:exportable must return the drawer.
        let publicRows = await drainStream(estate.recall(RecallFrame(filterChain: exportableChain), now: TestInstant.now))
        #expect(publicRows.map(\.id).contains(drawer.id),
                "after correctExportability(.public_), filter:exportable must return the drawer")

        // Mutate back to private.
        try await estate.mutate(rowID: drawer.id, kind: .correctExportability(.private_), now: TestInstant.now)

        // After lowering: filter:exportable must return empty again.
        let privateRows = await drainStream(estate.recall(RecallFrame(filterChain: exportableChain), now: TestInstant.now))
        #expect(privateRows.isEmpty,
                "after re-lowering to private, filter:exportable must return empty")
    }
}
