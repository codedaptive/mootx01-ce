// AriaV2LensDispatchCoverageTests+ErrorPaths.swift: lens dispatch throws for missing required arguments, and comparison lenses refuse the serving estate.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import AriaMCP

extension AriaV2LensDispatchCoverageTests {
    // MARK: - Error paths (dispatch() throws for missing required args)

    // These paths exercise the schema-decode layer: AriaV2RecallLensRequest
    // validates required args during init, throwing JSONRPCError before the
    // lower service is ever invoked. dispatch() propagates that throw to the caller.

    @Test("moot_lens_anticipate throws when targetKind is absent")
    func anticipateMissingTargetKindThrows() async throws {
        let d = try await makeDispatcher()
        await #expect(throws: (any Error).self, "dispatch must throw for missing required arg targetKind") {
            try await d.dispatch(name: "moot_lens_anticipate", arguments: .object([:]))
        }
    }

    @Test("moot_lens_constellation throws when wing is absent")
    func constellationMissingWingThrows() async throws {
        let d = try await makeDispatcher()
        await #expect(throws: (any Error).self, "dispatch must throw for missing required arg wing") {
            try await d.dispatch(name: "moot_lens_constellation", arguments: .object([:]))
        }
    }

    @Test("moot_lens_drift throws when splitAt is absent")
    func driftMissingSplitAtThrows() async throws {
        let d = try await makeDispatcher()
        await #expect(throws: (any Error).self, "dispatch must throw for missing required arg splitAt") {
            try await d.dispatch(name: "moot_lens_drift", arguments: .object([:]))
        }
    }

    @Test("moot_lens_rhythm throws when required args are absent")
    func rhythmMissingRequiredArgsThrows() async throws {
        let d = try await makeDispatcher()
        await #expect(throws: (any Error).self, "dispatch must throw for missing required rhythm args") {
            try await d.dispatch(name: "moot_lens_rhythm", arguments: .object([:]))
        }
    }

    /// The comparison lenses need a SECOND estate the caller can read; the
    /// serving estate's own id is refused exactly like an unregistered one.
    @Test("moot_lens_overlap and moot_lens_divergence refuse the serving estate itself")
    func comparisonLensesRefuseTheEstateItself() async throws {
        let d = try await makeDispatcher()
        let status = try await d.dispatch(name: "moot_estate_status", arguments: .object([:]))
        let ownID = try #require(data(status)["estate_id"]?.stringValue)
        for name in ["moot_lens_overlap", "moot_lens_divergence"] {
            let result = try await d.dispatch(
                name: name, arguments: .object(["comparison_estate_id": .string(ownID)]))
            #expect(isError(result), "\(name) must refuse a self comparison; got: \(result)")
            let code = result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"]?.stringValue
            #expect(code == "lens_unavailable", "\(name): got \(String(describing: code))")
        }
    }
}
