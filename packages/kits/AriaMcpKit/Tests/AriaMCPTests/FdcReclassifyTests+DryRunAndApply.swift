// FdcReclassifyTests+DryRunAndApply.swift: the compact-text receipt, the dry run, and apply in suspectOnly and all modes.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension FdcReclassifyTests {

    // MARK: — compact-text prefix gate

    // The compact text report is built in AriaV2DataMobilityConfirmation+Reclassify.swift.
    // The receipt must not expose the selected estate identity.
    @Test func compactTextPrefixAndEstateArePresent() async throws {
        let (kit, handle, dispatcher) = try await makeDispatcher()
        _ = try await capture(kit, handle, content: "sample content", code: "362.4", qid: "Q12131")
        let result = try await dispatcher.dispatch(
            name: "moot_reclassify_fdc",
            arguments: .object([:]))
        let text = compactText(result)
        #expect(text.hasPrefix("fdc_reclassify complete."))
        #expect(!text.lowercased().contains(handle.estateUUID.uuidString.lowercased()))
        #expect(!text.contains("estate:"))
    }

    @Test func dryRunReportsSuspectButDoesNotMutate() async throws {
        let (kit, handle, dispatcher) = try await makeDispatcher()
        let id = try await capture(
            kit,
            handle,
            content: "```bash\nread_signal && git status --short\n```",
            code: "362.4",
            qid: "Q12131")

        let result = try await dispatcher.dispatch(
            name: "moot_reclassify_fdc",
            arguments: .object([:])
        )
        let d = try data(result)
        #expect(d["applied"] == nil)
        #expect(d["estate_id"] == nil)
        #expect(d["mode"] == .string("suspectOnly"))
        #expect(d["candidates"] == .integer(1))
        #expect(d["would_update"] == .integer(1))
        let changes = try #require(d["changes"]?.arrayValue)
        #expect(changes.first?.objectValue?["id"] == .string(id))
        #expect(changes.first?.objectValue?["old_code"] == .string("362.4"))
        #expect(changes.first?.objectValue?["new_code"] == .string("000"))
        // old_qid is emitted by AriaV2DataMobility and declared in the
        // conformance schema; this assertion keeps the field from being
        // silently dropped.
        #expect(changes.first?.objectValue?["old_qid"] == .string("Q12131"))
        #expect(try await storedCode(kit, handle, id: id) == "362.4")
        #expect(try await fdcFloor(kit, handle) == nil)
    }

    @Test func allModeReclassifiesStoredCodeKindsAndAddsLanguageQID() async throws {
        let (kit, handle, dispatcher) = try await makeDispatcher()
        let shortID = try await capture(
            kit, handle, content: "x += 1", code: "362.4", kind: .code)
        let swiftID = try await capture(
            kit, handle,
            content: "import Foundation\npublic struct User { public let name: String }",
            code: "005", kind: .code)

        let result = try await dispatcher.dispatch(
            name: "moot_reclassify_fdc",
            arguments: .object(["apply": .bool(true), "mode": .string("all")]))
        let d = try data(result)
        #expect(d["updated"] == .integer(2))

        let short = try await storedDrawer(kit, handle, id: shortID)
        #expect(short.udcCode == "005")
        #expect(short.wikidataQID == nil)
        let swift = try await storedDrawer(kit, handle, id: swiftID)
        #expect(swift.udcCode == "005")
        #expect(swift.wikidataQID == "Q17118377")
    }

    @Test func suspectOnlyAddsMissingLanguageQIDWhenCodeIsUnchanged() async throws {
        let (kit, handle, dispatcher) = try await makeDispatcher()
        let id = try await capture(
            kit, handle,
            content: "import Foundation\npublic struct User { public let name: String }",
            code: "005", kind: .code)

        let result = try await dispatcher.dispatch(
            name: "moot_reclassify_fdc",
            arguments: .object(["apply": .bool(true)]))
        let d = try data(result)
        #expect(d["mode"] == .string("suspectOnly"))
        #expect(d["updated"] == .integer(1))
        #expect(try await storedDrawer(kit, handle, id: id).wikidataQID == "Q17118377")
        #expect(try await fdcFloor(kit, handle) == nil)
    }

    @Test func applyRepairsSuspectFalsePositiveToUnclassifiedSentinel() async throws {
        let (kit, handle, dispatcher) = try await makeDispatcher()
        let id = try await capture(
            kit,
            handle,
            content: "git update-index --refresh && rm .git/index.lock",
            code: "362.4",
            qid: "Q12131")

        let result = try await dispatcher.dispatch(
            name: "moot_reclassify_fdc",
            arguments: .object(["apply": .bool(true), "mode": .string("all")])
        )
        let d = try data(result)
        #expect(d["applied"] == nil)
        #expect(d["fdc_data_version"]?.stringValue?.isEmpty == false)
        #expect(d["floor_stamp"] == .string("stamped"))
        #expect(d["updated"] == .integer(1))
        #expect(try await storedCode(kit, handle, id: id) == "000")
        #expect(try await fdcFloor(kit, handle)?.contains("classifier:4.2.0") == true)

        let status = try await dispatcher.dispatch(
            name: "moot_estate_status", arguments: .object([:]))
        let statusData = try data(status)
        #expect(statusData["fdc_recalculation"] == .string("current"))
    }
}
