// FdcReclassifyTests.swift: the moot_reclassify_fdc tool suite, and its invalid-argument refusals.
//
// The suite's other tests are in FdcReclassifyTests+DryRunAndApply.swift,
// FdcReclassifyTests+FloorStamp.swift and FdcReclassifyTests+AnchorIntegrity.swift;
// the shared harness is in FdcReclassifyTests+Support.swift.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

@Suite("FDC reclassification tool", .serialized)
struct FdcReclassifyTests {
    static let fdcFloorKey = "aria.fdc.recalced_data_version"

    // MARK: — invalid argument refusals (gate: dispatch must throw)

    // If either guard in AriaV2DataMobility (mode, or limit range) is
    // removed, dispatch() no longer throws and `caught` stays nil — the
    // #require fires, proving the guard is load-bearing.

    @Test func unknownModeIsRefused() async throws {
        let (_, _, dispatcher) = try await makeDispatcher()
        var caught: JSONRPCError? = nil
        do {
            _ = try await dispatcher.dispatch(
                name: "moot_reclassify_fdc",
                arguments: .object(["mode": .string("everything")]))
        } catch let e as JSONRPCError {
            caught = e
        }
        let error = try #require(caught, "unrecognised mode must produce a JSONRPCError")
        #expect(error.data?.objectValue?["path"] == .string("$.mode"),
            "error path must identify the rejected argument")
        #expect(error.data?.objectValue?["message"]?.stringValue?.contains("suspectOnly") == true,
            "error message must name the accepted values")
    }

    @Test func limitZeroIsRefused() async throws {
        let (_, _, dispatcher) = try await makeDispatcher()
        var caught: JSONRPCError? = nil
        do {
            _ = try await dispatcher.dispatch(
                name: "moot_reclassify_fdc",
                arguments: .object(["limit": .integer(0)]))
        } catch let e as JSONRPCError {
            caught = e
        }
        let error = try #require(caught, "limit=0 must produce a JSONRPCError")
        #expect(error.data?.objectValue?["path"] == .string("$.limit"),
            "error path must identify the rejected argument")
        #expect(error.data?.objectValue?["message"]?.stringValue?.contains("50000") == true,
            "error message must state the accepted range")
    }

    @Test func limitAboveMaxIsRefused() async throws {
        let (_, _, dispatcher) = try await makeDispatcher()
        var caught: JSONRPCError? = nil
        do {
            _ = try await dispatcher.dispatch(
                name: "moot_reclassify_fdc",
                arguments: .object(["limit": .integer(50001)]))
        } catch let e as JSONRPCError {
            caught = e
        }
        let error = try #require(caught, "limit=50001 must produce a JSONRPCError")
        #expect(error.data?.objectValue?["path"] == .string("$.limit"),
            "error path must identify the rejected argument")
        #expect(error.data?.objectValue?["message"]?.stringValue?.contains("50000") == true,
            "error message must state the accepted range")
    }
}
