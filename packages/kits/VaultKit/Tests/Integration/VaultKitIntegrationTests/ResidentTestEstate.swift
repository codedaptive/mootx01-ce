import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import VaultKit
import VaultKitTestSupport

/// Creates and opens a fresh in-memory estate, owned by a unique owner whose
/// identifier starts with `ownerPrefix`. Shared by VaultBridgeWithholdingTests,
/// VaultResidentExportRecheckTests, ResidentRestartStampTests, VaultResidentStartRefusalTests,
/// VaultResidentStartupWindowTests, DiskResidentVaultFilesTests and the resident clock
/// and cancelled-start tests in VaultResidentDiskClockTests.swift (suite VaultResidentDiskTests).
func openResidentTestEstate(ownerPrefix: String) async throws -> (GeniusLocusKit, EstateHandle) {
    let kit = GeniusLocusKit()
    let owner = OwnerCredentials(ownerIdentifier: "\(ownerPrefix)-\(UUID())")
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory))
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
    let handle = try await kit.open(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
    return (kit, handle)
}

/// Collects the changed paths a `VaultWatcher` reports, for DiskResidentVaultFilesTests.
actor SnapshotChangeCollector {
    private var changed: [String] = []
    func append(_ paths: [String]) { changed.append(contentsOf: paths) }
    func allChanged() -> [String] { changed }
}

/// Capture a public `gate/conflicts` drawer for VaultResidentExportRecheckTests.
func recheckCapture(
    _ kit: GeniusLocusKit, _ handle: EstateHandle, body: String, lineage: UUID? = nil, time: Date
) async throws -> Drawer {
    try await kit.capture(handle, CaptureFrame(
        content: body, channel: .typed, room: "conflicts", latticeAnchor: LatticeAnchor(udcCode: "000"),
        addedBy: "export-recheck", embeddingModelID: "test-v1", lineageID: lineage,
        exportability: .public_, wing: "gate"), now: time)
}

/// A resident service started on an in-memory vault with three exported public
/// notes, for VaultResidentExportRecheckTests: the target an edit is injected into,
/// a trigger whose edit makes the drain import, and a note left unchanged.
struct RecheckFixture {
    let files: MemoryResidentVaultFiles
    let kit: GeniusLocusKit
    let handle: EstateHandle
    let service: VaultResidentService
    let target: Drawer
    let targetURL: URL
    let triggerURL: URL
    let unchanged: Drawer
    let unchangedURL: URL
    let vaultEdit: String
    let triggerEdit: String

    static func make() async throws -> RecheckFixture {
        let files = MemoryResidentVaultFiles()
        let (kit, handle) = try await openResidentTestEstate(ownerPrefix: "export-recheck")
        let time = Date(timeIntervalSince1970: 1_750_000_000)
        let target = try await recheckCapture(kit, handle, body: "# Target\nOriginal target.", time: time)
        let trigger = try await recheckCapture(kit, handle, body: "# Trigger\nOriginal trigger.", time: time)
        let unchanged = try await recheckCapture(kit, handle, body: "# Unchanged\nOriginal unchanged.", time: time)
        let service = VaultResidentService(kit: kit, handle: handle, files: files,
                                           pollIntervalSeconds: 3600, estatePollSeconds: 3600, now: { time })
        try await service.start()
        func url(_ body: String, _ drawer: Drawer) -> URL {
            files.vaultURL.appendingPathComponent("gate/conflicts/\(DrawerMapping.slug(from: body, id: drawer.lineageID)).md")
        }
        let targetURL = url("# Target\nOriginal target.", target)
        let triggerURL = url("# Trigger\nOriginal trigger.", trigger)
        let unchangedURL = url("# Unchanged\nOriginal unchanged.", unchanged)
        let original = try files.read(targetURL)
        try #require(original.contains("Original target."))
        let triggerText = try files.read(triggerURL)
        let frontmatter = try #require(triggerText.range(of: "---\n"))
        return RecheckFixture(
            files: files, kit: kit, handle: handle, service: service, target: target, targetURL: targetURL,
            triggerURL: triggerURL, unchanged: unchanged, unchangedURL: unchangedURL,
            vaultEdit: original.replacingOccurrences(of: "Original target.", with: "Vault edit."),
            triggerEdit: triggerText.replacingOccurrences(of: "---\n", with: "---\ntrigger: yes\n", range: frontmatter))
    }

    func believed() async throws -> [String] {
        try await kit.drawers(in: handle, carryingLineages: [target.lineageID]).filter(\.isCurrentlyBelieved).map(\.content)
    }
}

#if os(macOS)
enum BoundedOutcome<T: Sendable>: Sendable {
    case value(T)
    case failed(any Error)
    case timedOut
}

/// Bounds the test's wait, not an operation parked on an uncancellable read.
/// Unstructured tasks let the caller return without waiting for that read.
/// Shared by MCPChildSpawnTests.swift and MCPStdioClientStderrTests.swift.
func firstOutcome<T: Sendable>(
    within timeout: Duration,
    _ operation: @escaping @Sendable () async throws -> T
) async -> BoundedOutcome<T> {
    let (outcomes, continuation) = AsyncStream<BoundedOutcome<T>>.makeStream()
    let deadline = ContinuousClock.now.advanced(by: timeout)
    Task {
        do {
            continuation.yield(.value(try await operation()))
        } catch {
            continuation.yield(.failed(error))
        }
    }
    let deadlineTask = Task {
        try? await Task.sleep(until: deadline, clock: .continuous)
        continuation.yield(.timedOut)
    }
    var iterator = outcomes.makeAsyncIterator()
    let outcome = await iterator.next() ?? .timedOut
    deadlineTask.cancel()
    continuation.finish()
    return outcome
}
#endif
