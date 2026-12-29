// SubjectSurfaceTests+DebtAndFilters.swift: the missing_subject debt list, set_subject backfill, and the memory_list filters.
import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension SubjectSurfaceTests {

    /// Debt enumeration and setSubject round-trip.
    /// Arg names: memory_id, set_subject.
    /// v2 success compact text for update: "Updated memory."
    @Test func missingSubjectFilterListsExactlyTheDebtRowsAndSetSubjectClearsThem() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "subject-debt"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // One drawer WITH a subject (through the boundary) …
        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("Filed with a subject."),
                "subject": .string("Row filed with a subject at capture."),
                "location": .string("subject-tests"),
            ]))
        // … and one WITHOUT (direct seam — the intake shape).
        let debtID = try await captureWithoutSubject(
            kit: kit, handle: handle,
            content: "Imported without a subject.", room: "subject-tests")

        // The debt enumerator lists exactly the subject-less row, id-only.
        let listed = try await dispatcher.dispatch(
            name: "moot_memory_list",
            arguments: .object([
                "wing": .string(LocusKit.defaultWingName),
                "filter": .string("missing_subject"),
            ]))
        let listText = text(of: listed)
        // v2 compact text: "Enumerated N authorized memories from a complete current inventory."
        // IDs live in structuredContent.data.memories[].memory_id (not in compact text).
        #expect(listText.contains("Enumerated 1"), "exactly one debt row expected: \(listText)")
        let listedStr = "\(listed)"
        #expect(listedStr.lowercased().contains(debtID.lowercased()),
                "debt row ID must appear in structured data; got: \(listedStr)")
        #expect(!listText.contains("Imported without a subject"),
                "debt rows are id-only — no content preview")

        // setSubject round-trip: backfill the debt row …
        // Arg names: memory_id, set_subject.
        let updated = try await dispatcher.dispatch(
            name: "moot_update_memory",
            arguments: .object([
                "memory_id": .string(debtID),
                "mutation": .string("set_subject"),
                "subject": .string("Imported row: subject backfilled interactively."),
            ]))
        let updatedText = text(of: updated)
        #expect(updatedText == "Updated memory.")
        #expect(updated.objectValue?["structuredContent"]?.objectValue?["data"] == .object([:]))

        // … and the debt list is now empty.
        let relisted = try await dispatcher.dispatch(
            name: "moot_memory_list",
            arguments: .object([
                "wing": .string(LocusKit.defaultWingName),
                "filter": .string("missing_subject"),
            ]))
        // v2 compact text: "Enumerated 0 authorized memories from a complete current inventory."
        #expect(text(of: relisted).contains("Enumerated 0"),
                "debt must be cleared after setSubject: \(text(of: relisted))")
    }

    /// setSubject without subject arg must be rejected.
    /// Mutation set_subject, memory_id.
    /// v2 decoder validates that set_subject requires subject and throws JSONRPCError.
    @Test func setSubjectWithoutSubjectArgIsRejected() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "subject-setsubject-missing"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let id = try await captureWithoutSubject(
            kit: kit, handle: handle, content: "needs a subject", room: "subject-tests")

        // v2: set_subject without subject arg — decoder validates and throws JSONRPCError.
        do {
            let result = try await dispatcher.dispatch(
                name: "moot_update_memory",
                arguments: .object([
                    "memory_id": .string(id),
                    "mutation": .string("set_subject"),
                ]))
            #expect(isError(result),
                "set_subject without subject arg must produce a tool-level error; got: \(result)")
        } catch let error as JSONRPCError {
            // v2 decoder rejected before dispatch — still the correct rejection.
            #expect(error.message.contains("subject"),
                "rejection must mention subject; got: \(error.message)")
        }
    }

    @Test func unknownFilterIsRejectedNamingTheAccepted() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "subject-badfilter"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        do {
            _ = try await dispatcher.dispatch(
                name: "moot_memory_list",
                arguments: .object([
                    "wing": .string(LocusKit.defaultWingName),
                    "filter": .string("bogus_filter"),
                ]))
            Issue.record("unknown filter must be rejected")
        } catch let error as JSONRPCError {
            #expect(error.message.contains("missing_subject"))
            #expect(error.message.contains("exportable"))
        }
    }

    /// The exportable list filter keeps only public-exportability rows. A
    /// private drawer in the same wing is listed without the filter and
    /// dropped with it, so the selector is not a no-op.
    @Test func exportableFilterListsOnlyPublicRows() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "subject-exportable-filter"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let publicID = try await captureWithExportability(
            kit: kit, handle: handle, content: "widget public record", exportability: .public_)
        let privateID = try await captureWithExportability(
            kit: kit, handle: handle, content: "widget private record", exportability: .private_)

        // Control: without the filter the private drawer is listed.
        let unfiltered = try await dispatcher.dispatch(
            name: "moot_memory_list",
            arguments: .object(["wing": .string(LocusKit.defaultWingName)]))
        #expect(!isError(unfiltered), "unfiltered list must succeed; got: \(unfiltered)")
        #expect("\(unfiltered)".lowercased().contains(privateID.lowercased()))

        let filtered = try await dispatcher.dispatch(
            name: "moot_memory_list",
            arguments: .object([
                "wing": .string(LocusKit.defaultWingName),
                "filter": .string("exportable"),
            ]))
        #expect(!isError(filtered), "exportable list must succeed; got: \(filtered)")
        let filteredText = "\(filtered)".lowercased()
        #expect(filteredText.contains(publicID.lowercased()))
        #expect(!filteredText.contains(privateID.lowercased()))
    }
}

extension SubjectSurfaceTests {
    /// Capture a drawer with an explicit exportability through the same direct
    /// GLK seam, so a list filter can be checked against a known public/private split.
    private func captureWithExportability(
        kit: GeniusLocusKit, handle: EstateHandle, content: String, exportability: AdjectiveExportability
    ) async throws -> String {
        let frame = CaptureFrame(
            content: content,
            channel: .actuator,
            room: "widget-export",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "subject-surface-tests",
            embeddingModelID: "default",
            exportability: exportability,
            wing: LocusKit.defaultWingName,
            subject: content
        )
        let drawer = try await kit.capture(handle, frame, mode: .regular, now: Self.fixtureCaptureInstant)
        return drawer.id
    }
}
