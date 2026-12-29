// DreamAssociatesDispatchTests+ProbeBounds.swift: associates=all reaches the sweep within allModeMaxProbe, runs on an estate
// with no VectorStore, and probes older items the default 50-probe cadence skips (Tests 3 to 5).

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension DreamAssociatesDispatchTests {
    // MARK: - Test 3 — associates=all reaches the sweep

    /// What this test proves: `associates: "all"` reaches step 3.5 and the
    /// sweep reports back.  The discriminating assertion is the `#require` on
    /// `associationsNonUniqueProbes` being PRESENT — absence means the sweep
    /// was skipped or the mode never reached the lower.
    ///
    /// What it does NOT prove: the probe cap.  With two planted items the
    /// `<= allModeMaxProbe` comparison holds for every possible limit,
    /// including an unbounded one, so it cannot discriminate.  The cap is
    /// gated by `dreamAssociatesAllSelectsMoreAssociationsThanDefault` below,
    /// which needs an estate larger than the default probe window.
    ///
    /// `associationsNonUniqueProbes` is NOT a probe count and NOT a dedup
    /// count.  Per `AssociateSweepReport.nonUniqueProbes` it counts
    /// (probe, lane) scans whose entire ladder pool was one distance tie
    /// group, so no clean cut existed and the lane contributed zero pairs.
    /// It is incremented once per probe PER LANE, so it can exceed `probed`.
    /// Pairs skipped for an existing association are the separate
    /// `deduplicated` field.
    @Test
    func dreamAssociatesAllUsesBoundedProbeNotUnlimited() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        // Plant two items with similar content — guarantees the VectorStore
        // has at least two indexed rows so step 3.5 runs.
        try await file("boundary test: probe limit constant is ten thousand", via: dispatcher)
        try await file("boundary check: probe limit constant is ten thousand items", via: dispatcher)

        let result = try await dispatcher.dispatch(
            name: "moot_dream",
            arguments: .object([
                "now": .string("2026-07-01T00:00:00Z"),
                "associates": .string("all"),
            ]))

        guard case let .object(obj) = result,
              let isErrorVal = obj["isError"],
              case let .bool(isError) = isErrorVal, !isError
        else {
            Issue.record("Unexpected result shape: \(result)")
            return
        }

        // v2 puts structured fields in structuredContent.data.
        // associationsNonUniqueProbes is present whenever the sweep ran — its
        // absence means the sweep was skipped or the "all" mode didn't reach
        // the lower.
        let data = try #require(
            obj["structuredContent"]?.objectValue?["data"]?.objectValue,
            "structuredContent.data must be present in a successful v2 response")
        let nonUniqueProbes = try #require(
            data["associationsNonUniqueProbes"]?.integerValue,
            "associates=all must produce associationsNonUniqueProbes in data")
        // Constant pin: the bound is 10_000.  With 2 items every probe is
        // trivially within the cap, but the assertion is unconditional so the
        // test fails if the field is absent (mode was wrong or step was skipped).
        #expect(nonUniqueProbes <= AriaV2Dream.GeniusLocusLower.allModeMaxProbe,
                "associates=all non-unique-probes must be <= allModeMaxProbe (\(AriaV2Dream.GeniusLocusLower.allModeMaxProbe)); got \(nonUniqueProbes)")
        // Compile-time constant pin.
        #expect(AriaV2Dream.GeniusLocusLower.allModeMaxProbe == 10_000,
                "allModeMaxProbe must be 10_000")
    }

    // MARK: - Test 4 — allModeMaxProbe constant value is 10_000

    /// Documents that `AriaV2Dream.GeniusLocusLower.allModeMaxProbe` is 10_000.
    /// The behavioral enforcement is that the `probeLimit` `GeniusLocusLower.run`
    /// passes to the sweep is always an `Int` (never `nil`), so probing is never unbounded.
    /// The constant is reachable through `@testable import` so the pin is made directly
    /// in Test 3 above; this test confirms no-crash on an estate without a
    /// VectorStore (the sweep is a no-op, not an error).
    @Test
    func dreamAllModeMaxProbeConstantIsDocumented() async throws {
        // Smoke: the "all" path must not crash when the estate has no VectorStore.
        // The constant-value pin (#expect == 10_000) lives in Test 3 alongside
        // the bounded-probe assertion.  Placing it there keeps the pin
        // unconditionally verified whenever the sweep runs.
        //
        // Run the tool on a bare estate to confirm the "all" path compiles and
        // executes without crashing even on an estate with no VectorStore.
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "dream-all-cap-test")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        defer { Task { try? await kit.close(handle) } }

        let result = try await dispatcher.dispatch(
            name: "moot_dream",
            arguments: .object([
                "now": .string("2026-07-01T00:00:00Z"),
                "associates": .string("all"),
            ]))

        guard case let .object(obj) = result,
              let isErrorVal = obj["isError"],
              case let .bool(isError) = isErrorVal
        else {
            Issue.record("Unexpected result shape: \(result)")
            return
        }
        #expect(!isError, "moot_dream associates=all on empty estate must not error")
    }

    // MARK: - Test 5 — associates=all reaches older items that default mode skips

    /// When the estate has more items than the default 50-probe cadence, the
    /// `associates="all"` mode must write more associations than the default mode
    /// because it probes items that are older than the default's recency window.
    ///
    /// Setup: two clusters, both planted via the wired VectorStore so proximity
    /// pairs are detectable:
    ///   - Cluster B (8 items, planted first / oldest): "quantum error qubit N"
    ///     variations — all similar to each other, dissimilar to cluster A.
    ///   - Cluster A (52 items, planted second / newest): "api timeout endpoint N"
    ///     variations — all similar to each other, dissimilar to cluster B.
    ///
    /// Default mode (50 probes): takes the 50 most recent items — all from
    /// cluster A.  kNN finds cluster-A pairs only.  Cluster B is beyond the
    /// probe window and generates zero associations in this mode.
    ///
    /// All mode (10_000 probes): probes all 60 items.  kNN finds cluster-A
    /// pairs AND cluster-B pairs → `associationsWritten` is strictly larger.
    ///
    /// Mutation gate: if `associates="all"` mode is made to use the same 50-probe
    /// limit as default, both modes probe only the 50 most recent items → same
    /// result → assertion fails ✗.
    // slow: two real dream passes over separately seeded estates must cross the
    // fixed 50-probe default; the selected dispatch path has no probe-limit seam.
    @Test
    func dreamAssociatesAllSelectsMoreAssociationsThanDefault() async throws {
        // --- Estate 1: default-mode run ---
        let (defaultDispatcher, defaultKit, defaultHandle) = try await makeDispatcher()
        defer { Task { try? await defaultKit.close(defaultHandle) } }

        // Plant cluster B first (will be older / beyond default probe window).
        for i in 1...8 {
            try await file("quantum error qubit alignment \(i) correction", via: defaultDispatcher)
        }
        // Plant cluster A second (will be newest / within default probe window).
        for i in 1...52 {
            try await file("api timeout endpoint \(i) seconds response time", via: defaultDispatcher)
        }

        let defaultResult = try await defaultDispatcher.dispatch(
            name: "moot_dream",
            arguments: .object([
                "now": .string("2026-08-01T00:00:00Z"),
                // No `associates` arg → default 50-probe cadence.
            ]))

        guard case let .object(defaultObj) = defaultResult,
              case .bool(false)? = defaultObj["isError"]
        else {
            Issue.record("Default-mode dream failed: \(defaultResult)")
            return
        }
        let defaultData = try #require(
            defaultObj["structuredContent"]?.objectValue?["data"]?.objectValue,
            "default-mode structuredContent.data must be present")
        // #require, not `?? 0`: a missing key would silently degrade the
        // comparison below to `allWritten > 0`, which passes for reasons that
        // have nothing to do with the probe window.
        let defaultWritten = try #require(
            defaultData["associationsWritten"]?.integerValue,
            "default-mode dream must report associationsWritten")

        // --- Estate 2: all-mode run (same content, fresh estate) ---
        let (allDispatcher, allKit, allHandle) = try await makeDispatcher()
        defer { Task { try? await allKit.close(allHandle) } }

        for i in 1...8 {
            try await file("quantum error qubit alignment \(i) correction", via: allDispatcher)
        }
        for i in 1...52 {
            try await file("api timeout endpoint \(i) seconds response time", via: allDispatcher)
        }

        let allResult = try await allDispatcher.dispatch(
            name: "moot_dream",
            arguments: .object([
                "now": .string("2026-08-01T00:00:00Z"),
                "associates": .string("all"),
            ]))

        guard case let .object(allObj) = allResult,
              case .bool(false)? = allObj["isError"]
        else {
            Issue.record("All-mode dream failed: \(allResult)")
            return
        }
        let allData = try #require(
            allObj["structuredContent"]?.objectValue?["data"]?.objectValue,
            "all-mode structuredContent.data must be present")
        let allWritten = try #require(
            allData["associationsWritten"]?.integerValue,
            "associates=all must produce associationsWritten in data")

        // All mode must have probed cluster B (8 older items beyond default's
        // recency window) and written their associations too.
        #expect(allWritten > defaultWritten,
                "associates=all must write more associations than default cadence; all=\(allWritten) default=\(defaultWritten)")
    }
}
