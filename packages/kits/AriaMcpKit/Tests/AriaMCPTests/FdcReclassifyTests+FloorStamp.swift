// FdcReclassifyTests+FloorStamp.swift: when apply stamps the estate-wide FDC floor, when it refuses to, and how moot_estate_status reports a missing or stale floor.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension FdcReclassifyTests {

    @Test func suspectOnlyDoesNotOverwriteBroadCodeChangeWithoutAllMode() async throws {
        let (kit, handle, dispatcher) = try await makeDispatcher()
        _ = try await capture(
            kit,
            handle,
            content: "Biology is the scientific study of life and living organisms " +
                "including their physical structure chemical processes molecular " +
                "interactions physiological mechanisms and evolution",
            code: "362.4")

        let conservative = try await dispatcher.dispatch(
            name: "moot_reclassify_fdc",
            arguments: .object([:])
        )
        let conservativeData = try data(conservative)
        // A biology drawer reclassifies to a real subject code (not the 000 sentinel),
        // so suspectOnly mode produces 0 candidates and skips the change as non-suspect.
        #expect(conservativeData["candidates"] == .integer(0))
        #expect(conservativeData["skipped_non_candidate_changes"] == .integer(1))
        // The note in AriaV2DataMobilityConfirmation+Reclassify appends "rerun with mode=all"
        // to compact text, but the fdc_recalculation_version field includes a
        // 64-char SHA256 hash (~168 chars alone) that pushes the dry-run report
        // well past the 512-scalar truncation. The note is unreachable from
        // content[0].text. Gate the triggering condition via the apply=true path
        // instead: the floor_stamp field in structured data says "mode=all is
        // required" when suspectOnly mode leaves non-candidate changes unprocessed.
        let appliedConservative = try await dispatcher.dispatch(
            name: "moot_reclassify_fdc",
            arguments: .object(["apply": .bool(true)])
        )
        let appliedData = try data(appliedConservative)
        #expect(appliedData["skipped_non_candidate_changes"] == .integer(1))
        #expect(
            appliedData["floor_stamp"] == .string(
                "skipped: mode=all is required for an estate-wide floor"),
            "suspectOnly with non-suspect changes skipped must advise mode=all as remedy"
        )

        let reset = try await dispatcher.dispatch(
            name: "moot_reclassify_fdc",
            arguments: .object(["mode": .string("all")])
        )
        let resetData = try data(reset)
        #expect(resetData["mode"] == nil)
        #expect(resetData["candidates"] == .integer(1))
        #expect(resetData["would_update"] == .integer(1))
        #expect(try await fdcFloor(kit, handle) == nil)
    }

    @Test func applyDoesNotStampFloorWhenLimited() async throws {
        let (kit, handle, dispatcher) = try await makeDispatcher()
        _ = try await capture(
            kit,
            handle,
            content: "git update-index --refresh && rm .git/index.lock",
            code: "362.4",
            qid: "Q12131")

        let result = try await dispatcher.dispatch(
            name: "moot_reclassify_fdc",
            arguments: .object([
                "apply": .bool(true), "mode": .string("all"), "limit": .integer(1)
            ])
        )
        let d = try data(result)
        #expect(d["applied"] == nil)
        #expect(d["floor_stamp"] == .string("skipped: limited run cannot update estate-wide floor"))
        #expect(try await fdcFloor(kit, handle) == nil)
    }

    @Test func conservativeApplyDoesNotStampEstateFloor() async throws {
        let (kit, handle, dispatcher) = try await makeDispatcher()
        _ = try await capture(
            kit,
            handle,
            content: "Biology is the scientific study of life and living organisms " +
                "including their physical structure chemical processes molecular " +
                "interactions physiological mechanisms and evolution",
            code: "362.4")

        let result = try await dispatcher.dispatch(
            name: "moot_reclassify_fdc",
            arguments: .object(["apply": .bool(true)])
        )
        let d = try data(result)
        #expect(d["applied"] == nil)
        #expect(d["skipped_non_candidate_changes"] == .integer(1))
        #expect(d["floor_stamp"] == .string("skipped: mode=all is required for an estate-wide floor"))
        #expect(try await fdcFloor(kit, handle) == nil)
    }

    @Test func quiescedSelectedFDCApplyDoesNotReanchorOrStampFloor() async throws {
        let (kit, handle, reopen) = try await makeMemoryTestEstate(
            ownerIdentifier: "fdc-reclassify-tests", now: Date(timeIntervalSince1970: 1_700_000_000))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle, serverIdentity: "fdc-test")
        let id = try await capture(
            kit, handle, content: "x += 1", code: "362.4", kind: .code)
        let floorBefore = try await fdcFloor(kit, handle)
        try await kit.quiesce(handle)
        #expect(await kit.mountState(for: handle) == .quiesced)

        let result = try await dispatcher.dispatch(
            name: "moot_reclassify_fdc",
            arguments: .object(["apply": .bool(true), "mode": .string("all")]))
        #expect(result.objectValue?["isError"] == .bool(true),
                "a quiesced selected FDC apply must be refused")
        let reopened = try await reopen()
        #expect(try await storedCode(kit, reopened, id: id) == "362.4",
                "the refused apply must not change the anchor")
        #expect(try await fdcFloor(kit, reopened) == floorBefore,
                "the refused apply must not stamp the fixed FDC floor")
        try await kit.close(reopened)
    }

    @Test func estateStatusDistinguishesMissingAndStaleFDCFloors() async throws {
        let (kit, handle, dispatcher) = try await makeDispatcher()
        let missing = try await dispatcher.dispatch(
            name: "moot_estate_status", arguments: .object([:]))
        let missingData = try data(missing)
        #expect(missingData["fdc_recalculation"] == .string("missing"))

        try await kit.stampFDCRecalculationFloor(handle, value: "classifier:old")
        let stale = try await dispatcher.dispatch(
            name: "moot_estate_status", arguments: .object([:]))
        let staleData = try data(stale)
        #expect(staleData["fdc_recalculation"] == .string("stale"))
    }
}
