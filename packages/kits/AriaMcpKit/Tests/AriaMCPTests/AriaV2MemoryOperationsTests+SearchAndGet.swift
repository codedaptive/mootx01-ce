// AriaV2MemoryOperationsTests+SearchAndGet.swift: search rows, get, skim and the provenance-sensitivity gate, each through authorization.
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import Testing
@testable import AriaMCP

extension AriaV2MemoryOperationsTests {
    @Test func searchProjectsCompactRowsAndNeverLeaksUnauthorizedContent() async throws {
        let visible = record(firstID, content: String(repeating: "🙂", count: 513))
        let hidden = record(hiddenID, content: "secret", authorized: false)
        let backend = FakeMemoryBackend(records: [visible, hidden])
        let ledger = FakeLedger()
        let operations = service(backend: backend, ledger: ledger)
        let response = try await operations.search(arguments: .object(["query": .string("find planning")]))
        let rows = response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["results"]?.arrayValue
        #expect(rows?.count == 1)
        #expect(rows?.first?.objectValue?["excerpt"]?.stringValue?.unicodeScalars.count == 512)
        let surfaced = await ledger.surfaced
        #expect(surfaced == [firstID])
    }

    @Test func searchDiscriminationIsStrictlyOptIn() async throws {
        let backend = FakeMemoryBackend(records: [record(firstID), record(hiddenID)])
        let operations = service(backend: backend)
        let omitted = try await operations.search(arguments: .object(["query": .string("find planning")]))
        let disabled = try await operations.search(arguments: .object([
            "query": .string("find planning"), "explain": .bool(false),
        ]))
        let enabled = try await operations.search(arguments: .object([
            "query": .string("find planning"), "explain": .bool(true),
        ]))
        let text: (JSONValue) -> String = { response in
            response.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""
        }
        #expect(!text(omitted).contains("discrimination:"))
        #expect(!text(disabled).contains("discrimination:"))
        #expect(text(enabled).contains("discrimination:"))
    }

    // `subject` key must be present in compact search result rows.
    //
    // The compact row key set includes "subject". If
    // AriaV2MemoryOperations.compact renames or removes the "subject" key,
    // renderRows() silently returns nil for every row and the recall tool falls
    // back to compact text — the model stops receiving structured row content.
    // This gate discriminates that regression.
    //
    // To prove discrimination: rename "subject" to something else in
    // AriaV2MemoryOperations.compact, run this case, watch it go red.
    @Test func searchCompactRowsIncludeSubjectKey() async throws {
        let backend = FakeMemoryBackend(records: [record(firstID)])
        let operations = service(backend: backend)
        let response = try await operations.search(arguments: .object(["query": .string("find subject")]))
        let rows = response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["results"]?.arrayValue
        #expect(rows?.count == 1)
        // `subject` is the only field renderRows() renders for the model. A missing
        // or renamed key here means every recall row reaches the model as nil.
        #expect(rows?.first?.objectValue?["subject"] == .string("Subject"))
    }

    @Test func searchEnforcesPublicLimitAfterAuthorizationWhenLowerOverReturns() async throws {
        let ids = (0..<4).map { index in
            UUID(uuidString: String(format: "00000000-0000-4000-8000-%012d", index + 1))!
        }
        let backend = FakeMemoryBackend(records: ids.map { record($0) })
        let ledger = FakeLedger()
        let response = try await service(backend: backend, ledger: ledger).search(arguments: .object([
            "query": .string("bounded"), "limit": .integer(2),
        ]))
        let rows = response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["results"]?.arrayValue
        #expect(rows?.count == 2)
        #expect(await ledger.surfaced == Array(ids.prefix(2)))
    }

    @Test func getUsesSingleAuthorizedProjectionAndCollapsesMissingAndHidden() async throws {
        let backend = FakeMemoryBackend(records: [record(hiddenID, authorized: false)])
        let operations = service(backend: backend)
        let response = try await operations.get(arguments: .object(["memory_id": .string(hiddenID.uuidString.uppercased())]))
        #expect(response.objectValue?["isError"] == .bool(true))
        #expect(response.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("memory_not_found"))
    }

    @Test func getProjectsFullRowsWithCanonicalFetchReference() async throws {
        let backend = FakeMemoryBackend(records: [record(firstID, content: "Verbatim body")])
        let response = try await service(backend: backend).get(arguments: .object([
            "memory_id": .string(firstID.uuidString.uppercased()), "depth": .string("full"),
        ]))
        let row = response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memories"]?.arrayValue?.first?.objectValue
        #expect(row?["memory_id"]?.stringValue == firstID.uuidString.lowercased())
        #expect(row?["content"]?.stringValue == "Verbatim body")
        #expect(row?["fetch"]?.objectValue?["tool"]?.stringValue == "moot_memory_get")
    }

    @Test func productionGetAcceptsSwiftAndRustStorageUUIDSpellings() {
        // The production get reads every LocusID spelling: uppercase, then lowercase.
        let spellings = LocusID.spellings(firstID)
        #expect(spellings == [firstID.uuidString, firstID.uuidString.lowercased()])
    }

    @Test func skimReturnsOnlyPreviewAndPreservesFetchAndAuthorization() async throws {
        let body = (0..<50).map { "Event \($0) occurred in location \($0) with participant \($0)." }.joined(separator: "\n\n")
        let backend = FakeMemoryBackend(records: [record(firstID, content: body), record(hiddenID, content: "PRIVATE_SENTINEL", authorized: false)])
        let response = try await service(backend: backend).get(arguments: .object([
            "memory_ids": .array([.string(firstID.uuidString), .string(hiddenID.uuidString)]), "depth": .string("skim")]))
        let rows = try #require(response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memories"]?.arrayValue)
        #expect(rows.count == 1)
        let row = try #require(rows.first?.objectValue)
        let skim = try #require(row["skim"]?.objectValue)
        #expect(skim["complete"] == .bool(false))
        #expect(skim["budgetHonored"] == .bool(true))
        #expect(try #require(skim["text"]?.stringValue).utf8.count <= 512)
        #expect(skim["savings"]?.stringValue?.contains("🌱") == true)
        let display = try #require(response.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
        #expect(display.contains(try #require(skim["savings"]?.stringValue)))
        #expect(display.contains("budgetHonored: true"))
        #expect(row["content"] == nil && row["distilled"] == nil && row["tunnels"] == nil)
        #expect(skim["continuation"] == nil && skim["fullText"] == nil)
        #expect(row["fetch"]?.objectValue?["tool"] == .string("moot_memory_get"))
        #expect(!String(describing: response).contains("PRIVATE_SENTINEL"))
    }

    @Test func skimShortAndOversizedGroupsReportTruthfulFlags() throws {
        let limits = ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64)
        let short = try RecallSkim(original: "Maya approved the budget.", limits: limits)
        #expect(short.complete && short.budgetHonored)
        let long = try RecallSkim(original: String(repeating: "界", count: 600), limits: limits)
        #expect(long.complete && !long.budgetHonored)
        #expect(long.text.utf8.count > 512)
        #expect(try RecallSkim(original: "", limits: limits).text == "")
    }

    /// Twin of the Rust test of the same name. Capture
    /// takes only declared sensitivity tiers, so an undeclared raw cannot be
    /// captured: each drawer is captured as normal and its raw sensitivity
    /// field (provenance bits 30-35) is then
    /// rewritten at the row store, before the read through the live
    /// `moot_memory_get` dispatch.
    @Test func undeclared_raw_provenance_is_refused_where_normal_and_elevated_are_admitted() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "undeclared-raw-provenance")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        // (raw sensitivity field, admitted): 0 normal, 16 elevated, 8 undeclared.
        let rows: [(raw: Int64, admitted: Bool)] = [(0, true), (16, true), (8, false)]
        for row in rows {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: "Provenance raw \(row.raw)", channel: .typed, room: "provenance-gate",
                latticeAnchor: .udc("004"), addedBy: "provenance-gate-tests", embeddingModelID: "test-model-v1"),
                now: Date(timeIntervalSince1970: 1_700_000_000))
            let updated = try await storage.rowStore.update(
                table: "drawers",
                values: ["provenance": .bitmap((drawer.provenance & ~(Int64(0x3f) << 30)) | (row.raw << 30))],
                where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
            try #require(updated == 1, "raw \(row.raw): provenance rewrite")
            let result = try await dispatcher.dispatch(
                name: "moot_memory_get", arguments: .object(["memory_id": .string(drawer.id)]))
            let structured = result.objectValue?["structuredContent"]?.objectValue
            if row.admitted {
                #expect(result.objectValue?["isError"] != .bool(true), "raw \(row.raw): expected admission, got \(result)")
                #expect(structured?["data"]?.objectValue?["memories"]?.arrayValue?.count == 1, "raw \(row.raw)")
            } else {
                #expect(result.objectValue?["isError"] == .bool(true), "raw \(row.raw): expected refusal, got \(result)")
                #expect(structured?["error"]?.objectValue?["code"] == .string("memory_not_found"), "raw \(row.raw)")
            }
        }
    }

    /// Injects a record with a 600-character subject via `FakeMemoryBackend` and
    /// asserts that the compact operation truncates both `subject` and `context`
    /// to the 512-scalar compact form and that they are identical.
    ///
    /// Uses the fake backend rather than filing through `moot_file_memory` so the
    /// test bypasses `DrawerStore.subjectLengthContract` (120 chars), which would
    /// otherwise reject any subject longer than 120 chars.  The test directly
    /// exercises `AriaV2MemoryOperations.compact`, the production site that applies
    /// `compactText` to both fields.
    @Test func compact_row_subject_and_context_share_the_512_scalar_form() async throws {
        // 600-character subject cycling through the alphabet: a wrong slice yields a
        // visibly wrong string, unlike a run of identical characters.
        let base = "abcdefghijklmnopqrstuvwxyz"
        let longSubject = String(repeating: base, count: 23) + "ab"  // 23 × 26 + 2 = 600 chars

        // Build a record with the long subject and context directly — no filing gate.
        // The real estate backend populates record.context from the drawer subject;
        // the fake must do the same so compact() wires both fields.
        let longRecord = AriaV2MemoryRecord(
            memoryID: firstID,
            subject: longSubject,
            content: "Content",
            wing: "Agentic Memory",
            room: "Planning",
            filedAt: now,
            eventTime: now,
            lineageID: firstID,
            provenance: "mcp",
            context: longSubject,
            isAuthorized: true
        )
        let backend = FakeMemoryBackend(records: [longRecord])
        let operations = service(backend: backend)
        let response = try await operations.search(arguments: .object(["query": .string("compact-512-form")]))

        let rows = try #require(
            response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["results"]?.arrayValue,
            "search must return a results array")
        let first = try #require(rows.first?.objectValue, "search must return at least one row")

        let subject = try #require(first["subject"]?.stringValue, "row must carry a subject field")
        let context = try #require(first["context"]?.stringValue, "row must carry a context field")
        let compact = AriaV2Envelope.compactText(longSubject)

        #expect(subject == context,
                "subject and context must be identical in the compact search row")
        #expect(subject == compact,
                "subject must equal the 512-scalar compact form of the filed subject")
        #expect(subject.unicodeScalars.count == 512,
                "compact form must be exactly 512 scalars, not the raw 600-char subject")
    }

    /// Drives `moot_memory_search` through `ToolDispatcher` with a real in-memory
    /// estate so the full search path — including `record(for:authorized:tunnels:)` —
    /// is exercised end-to-end. Asserts that the compact search row carries the
    /// drawer's subject in its `context` field.
    @Test func search_row_context_carries_the_filed_subject() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "v2b-context-search")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let subject = "the drawer subject that context must carry"
        _ = try await dispatcher.dispatch(name: "moot_file_memory", arguments: .object([
            "content": .string(subject),
            "subject": .string(subject),
            "location": .string("context-field-tests"),
        ]))

        let result = try await dispatcher.dispatch(name: "moot_memory_search", arguments: .object([
            "query": .string(subject),
        ]))
        let rows = try #require(
            result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["results"]?.arrayValue,
            "search must return a results array")
        let first = try #require(rows.first?.objectValue, "search must return at least one row")
        #expect(
            first["context"]?.stringValue == subject,
            "compact search row must carry the drawer subject in the context field; got: \(String(describing: first["context"]))")
    }
}
