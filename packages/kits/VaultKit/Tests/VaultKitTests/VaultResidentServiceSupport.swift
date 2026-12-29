import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import VaultKitTestSupport
@testable import VaultKit

// Shared setup for the VaultResidentService unit suite: the lineage-lookup fault storage and the
// estate, vault and conflict-gate helpers that more than one VaultResidentServiceTests file uses.
// Over 150 lines: the shared fixture for the VaultResidentServiceTests files, the fault store and gate helpers live in one place.

/// Thrown by `LineageLookupFault` on its armed scan. It is a systemic storage
/// failure, so the row store re-throws it rather than skipping it as a corrupt row.
struct InjectedLineageLookupFailure: Error {}

/// One-shot fault for the resident lineage lookup. While armed, the next `drawers`
/// skip-corrupt scan throws and disarms, so any later scan succeeds.
actor LineageLookupFault {
    private var armed = false
    private(set) var thrownCount = 0

    func arm() { armed = true }
    func disarm() { armed = false }

    /// Throws once while armed. `LineageFaultRowStore` calls it before each `drawers` scan.
    func failIfArmed() throws {
        guard armed else { return }
        armed = false
        thrownCount += 1
        throw InjectedLineageLookupFailure()
    }
}

/// Forwards every `RowStore` requirement to `base`. Its skip-corrupt scan of `drawers`
/// consults the fault first, so the lineage lookup receives the injected throw.
struct LineageFaultRowStore: RowStore {
    let base: any RowStore
    let fault: LineageLookupFault

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await base.insert(table: table, values: values)
    }

    func upsert(
        table: String, values: [String: TypedValue], conflictColumns: [String]
    ) async throws -> RowHandle {
        try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }

    func update(
        table: String, values: [String: TypedValue], where predicate: StoragePredicate
    ) async throws -> Int {
        try await base.update(table: table, values: values, where: predicate)
    }

    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await base.delete(table: table, where: predicate)
    }

    func query(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?
    ) async throws -> [StorageRow] {
        try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await base.count(table: table, where: predicate)
    }

    func querySkipCorrupt(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?
    ) async throws -> (rows: [StorageRow], skipped: Int) {
        if table == "drawers" { try await fault.failIfArmed() }
        return try await base.querySkipCorrupt(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }

    func query(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?
    ) async throws -> [StorageRow] {
        try await base.query(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }

    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await base.insertSync(table: table, values: values)
    }

    func upsertSync(
        table: String, values: [String: TypedValue], conflictColumns: [String]
    ) async throws -> RowHandle {
        try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }

    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await base.deleteSync(table: table, where: predicate)
    }
}

struct LineageFaultStorage: ForwardingStorage {
    let base: any Storage
    let fault: LineageLookupFault

    var rowStore: any RowStore { LineageFaultRowStore(base: base.rowStore, fault: fault) }
}

extension VaultResidentServiceTests {

    func openEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "resident-tests-\(UUID())")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(
            storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        let handle = try await kit.open(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        return (kit, handle)
    }

    /// Default heading for the gate notes. The rename case overrides it because
    /// changing this heading changes the exported path.
    static let gateHeading = "# Conflict gate note"
    static let gateOriginalBody = "Estate original body."
    static let gateEstateEdit = "Estate edit text."
    static let gateVaultEdit = "Vault edit text."
    /// The resident clock and recall instant: after the estate's open and every gate capture,
    /// so the service's writes and the recalls follow the data each test writes.
    static let residentNow = Date(timeIntervalSince1970: 1_790_000_000)

    /// The whole gate note for a body: the heading, a newline, then the body.
    static func gateDocument(_ body: String) -> String {
        gateHeading + "\n" + body
    }

    /// Starts a resident service over a fresh vault and estate, runs `body`, and stops
    /// the service on every path. The default intervals are long, so a test drives its
    /// ticks by hand. `now` is the service clock's fixed instant.
    func withResidentGate(
        pollIntervalSeconds: Int = 3600, estatePollSeconds: Int = 3600, now: Date,
        _ body: (VaultResidentService, GeniusLocusKit, EstateHandle, URL) async throws -> Void
    ) async throws {
        let (kit, handle) = try await openEstate()
        let service = VaultResidentService(kit: kit, handle: handle, files: files,
                                           pollIntervalSeconds: pollIntervalSeconds,
                                           estatePollSeconds: estatePollSeconds, now: { now })
        try await service.start()
        do {
            try await body(service, kit, handle, files.vaultURL)
        } catch {
            await service.stop()
            throw error
        }
        await service.stop()
    }

    /// Captures a drawer in wing `gate`, room `conflicts`, public unless `exportability`
    /// says otherwise. A `lineageID` supersedes that lineage; overriding `heading`
    /// changes its exported path. `now` is the fixed instant for this write.
    func captureGateDrawer(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, body: String, lineageID: UUID? = nil,
        heading: String = Self.gateHeading, exportability: AdjectiveExportability = .public_,
        now: Date
    ) async throws -> Drawer {
        try await kit.capture(handle, CaptureFrame(
            content: heading + "\n" + body,
            channel: .typed,
            room: "conflicts",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "conflict-gate",
            embeddingModelID: "test-v1",
            lineageID: lineageID,
            exportability: exportability,
            wing: "gate"
        ), now: now)
    }

    /// The exported note's vault-relative path, `<wing>/<room>/<slug>.md`, the stable
    /// source key the exporter writes. The slug comes from the first heading.
    func gateNotePath(lineageID: UUID) -> String {
        "gate/conflicts/\(DrawerMapping.slug(from: Self.gateHeading, id: lineageID)).md"
    }

    /// Reads a vault note. A missing or unreadable note records an issue and reads as
    /// empty, so a `!contains` check on it cannot pass silently.
    func readVaultNote(_ url: URL) -> String {
        do {
            return try files.read(url)
        } catch {
            Issue.record("Vault note \(files.relativePath(url)) could not be read: \(error)")
            return ""
        }
    }

    /// Replaces the gate body in a vault note. The frontmatter (moot_id, wing, room) and
    /// the heading stay as the exporter wrote them.
    func editVaultGateBody(_ url: URL, to body: String) throws {
        try replaceVaultText(url, Self.gateOriginalBody, with: body)
    }

    /// Replaces `old` with `new` in a vault note, leaving the rest of the file as it is.
    /// The precondition fails when `old` is absent, so an edit cannot silently miss.
    func replaceVaultText(_ url: URL, _ old: String, with new: String) throws {
        let text = try files.read(url)
        try #require(text.contains(old), "Setup: the vault note must contain \(old). Vault note: \(text)")
        files.write(text.replacingOccurrences(of: old, with: new), to: url)
    }

    /// The content of every estate drawer in `lineageID` recalled at `now`, the recall instant.
    func believedGateContents(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, lineageID: UUID, now: Date
    ) async throws -> [String] {
        let drawers = try await kit.recall(handle, RecallFrame(
            filterChain: [.any([.unconfirmed, .userConfirmed, .automatedConfirmedOnly]), .currentlyBelieve],
            hydrationLevel: .full,
            limit: 100
        ), now: now)
        return drawers.filter { $0.lineageID == lineageID }.map(\.content)
    }

    /// Seeds one public gate drawer, exports it with one estate poll, and returns its
    /// lineage and the exported note's location. The precondition reads the note the
    /// export wrote, so a failed export fails here, not later.
    func seedAndExportGate(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, _ service: VaultResidentService, vault: URL
    ) async throws -> (lineageID: UUID, noteURL: URL) {
        let seed = try await captureGateDrawer(kit, handle, body: Self.gateOriginalBody, now: Date(timeIntervalSince1970: 1_750_000_000))
        await service.exportEstateNow()
        let noteURL = vault.appendingPathComponent(gateNotePath(lineageID: seed.lineageID))
        try #require(readVaultNote(noteURL).contains(Self.gateOriginalBody),
                     "Setup: the estate poll must export the public gate drawer")
        return (seed.lineageID, noteURL)
    }
}
