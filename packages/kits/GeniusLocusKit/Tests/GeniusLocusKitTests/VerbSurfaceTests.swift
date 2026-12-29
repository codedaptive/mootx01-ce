import Testing
import Foundation
import AriaLexiconLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

/// One round-trip per verb against a composed estate, plus the
/// AriaLexiconLib §7.2 acceptance-matrix conformance.
///
/// `capture`, `recall`, `withdraw`, `expunge`, `learn`, `propose`, and
/// `associate` round-trip through LocusKit's live verb surface.
/// `mutate` is fully implemented for all MutationKind cases; this suite
/// covers the `.confirm` confirmation round-trip and the state-axis
/// round-trips (`.contest`, `.resolve`). `reanchor` is live and covered by
/// a real round-trip (`reanchorRoundTrip`): captures a drawer, reanchors it,
/// recalls it, and verifies the updated lattice anchor. `propose` and
/// `associate` delegate to LocusKit; a missing target/endpoint produces
/// `VerbError.underlyingEstateFailure(verb:)`.
/// In every case the verb call reaches the GLK boundary, resolves the
/// handle through `estate(for:)`, and dispatches.
@Suite("Verb surface round-trips")
struct VerbSurfaceTests {

    /// In-memory storage seeded for one estate. Each call returns a
    /// fresh isolated storage so a verb test never sees another
    /// test's data.
    private func makeStorage() -> InMemoryStorage {
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        return InMemoryStorage(configuration: config)
    }

    /// Open one estate through `GeniusLocusKit` and return the kit and
    /// handle so each test can address the estate via the unified verb
    /// surface.
    func openOneEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-verb-tests")
        let storage = makeStorage()
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.writeInstant)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.writeInstant)
        return (kit, handle)
    }

    /// Canonical CaptureFrame the round-trip tests file when they need
    /// a row in the estate to act against. `content` varies per call
    /// so each test's drawer is identifiable in recall results.
    func captureFrame(content: String) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: "verb-tests",
            latticeAnchor: .udc("000"),
            addedBy: "verb-tests",
            embeddingModelID: "test-model-v1"
        )
    }

    // MARK: - refused-update receipt (R-205)

    @Test
    func remapDisciplineViolationYieldsTypedCase() async {
        let kit = GeniusLocusKit()
        let mapped = await kit.remap(verb: "mutate", error:
            LocusKitError.disciplineViolation(from: 1, to: 3, reason: "illegal belief transition"))
        guard case .disciplineViolation(let verb, let from, let to, let reason)? = mapped as? VerbError else {
            Issue.record("expected typed disciplineViolation, got \(mapped)")
            return
        }
        #expect(verb == "mutate")
        #expect(from == 1)
        #expect(to == 3)
        #expect(reason == "illegal belief transition")
    }

    @Test
    func remapDisciplineViolationKeepsRawStates() async {
        let kit = GeniusLocusKit()
        let mapped = await kit.remap(verb: "supersede", error:
            LocusKitError.disciplineViolation(from: 0, to: 7, reason: "x"))
        guard case .disciplineViolation(let verb, let from, let to, let reason)? = mapped as? VerbError else {
            Issue.record("expected typed disciplineViolation, got \(mapped)")
            return
        }
        #expect(verb == "supersede")
        #expect(from == 0)
        #expect(to == 7)
        #expect(reason == "x")
    }

    @Test
    func remapS3ConstantStillYieldsEverAcceptedRefused() async {
        let kit = GeniusLocusKit()
        let mapped = await kit.remap(verb: "expunge", error:
            LocusKitError.disciplineViolation(from: 1, to: 3,
                reason: DrawerStore.everAcceptedExpungeRefusal))
        guard case .everAcceptedRefused(let verb)? = mapped as? VerbError else {
            Issue.record("expected everAcceptedRefused, got \(mapped)")
            return
        }
        #expect(verb == "expunge")
    }

    @Test
    func verbSurfaceSurfacesDisciplineViolationTyped() async throws {
        let (kit, handle) = try await openOneEstate()
        let stored = try await kit.capture(handle, captureFrame(content: "already live revive target"), now: Self.writeInstant)
        let thrown = await #expect(throws: VerbError.self) {
            try await kit.mutate(handle, MutateFrame(rowID: stored.id, kind: .revive), now: Self.writeInstant)
        }
        guard case .disciplineViolation(let verb, let from, let to, let reason)? = thrown else {
            Issue.record("expected typed disciplineViolation, got \(String(describing: thrown))")
            return
        }
        #expect(verb == "mutate")
        #expect(from == State.active.rawValue)
        #expect(to == State.active.rawValue)
        #expect(reason == "revive: row is already live (\(State.active)); revive applies only to historical Cluster-B states")
    }

    // MARK: - capture round-trip

    /// `capture` then `recall`: a row filed through the GLK verb
    /// surface is recoverable through the GLK verb surface.
    @Test
    func captureThenRecall() async throws {
        let (kit, handle) = try await openOneEstate()
        let stored = try await kit.capture(handle, captureFrame(content: "captured row"), now: Self.writeInstant)
        let rows = try await kit.recall(handle, recallAllActive(), now: Self.writeInstant)
        #expect(rows.contains { $0.id == stored.id },
                "captured drawer should appear in recall results")
    }

    /// Fixed caller instant for the write-clock tests; whole seconds so the
    /// ISO8601 millisecond codec round-trips it exactly.
    static let writeInstant = Date(timeIntervalSince1970: 1_767_225_600)

    /// Row-only `capture(_:_:now:)` stamps the caller's `now` as `filedAt`
    /// on the returned and the persisted row; an explicit `eventTime` is kept.
    @Test
    func rowOnlyCaptureStampsCallerInstant() async throws {
        let (kit, handle) = try await openOneEstate()
        let estate = try await kit.estate(for: handle)
        let plain = try await kit.capture(handle, captureFrame(content: "caller clock row"), now: Self.writeInstant)
        #expect(plain.filedAt == Self.writeInstant)

        let eventTime = Date(timeIntervalSince1970: 1_700_000_000)
        var dated = captureFrame(content: "caller clock dated row")
        dated.eventTime = eventTime
        let datedRow = try await kit.capture(handle, dated, now: Self.writeInstant)
        #expect(datedRow.filedAt == Self.writeInstant)
        #expect(datedRow.eventTime == eventTime)

        let persisted = try await estate.getDrawers(ids: [plain.id, datedRow.id])
        let storedPlain = try #require(persisted.first { $0.id == plain.id })
        let storedDated = try #require(persisted.first { $0.id == datedRow.id })
        #expect(storedPlain.filedAt == Self.writeInstant)
        #expect(storedDated.filedAt == Self.writeInstant)
        #expect(storedDated.eventTime == eventTime)
    }

    /// `captureTunnel(_:_:now:)` stamps the caller's `now` as the tunnel's
    /// `filedAt`, returned and persisted.
    @Test
    func tunnelCaptureStampsCallerInstant() async throws {
        let (kit, handle) = try await openOneEstate()
        let estate = try await kit.estate(for: handle)
        let tunnel = try await kit.captureTunnel(handle, TunnelCaptureFrame(
            sourceWing: "source", sourceRoom: "room-a",
            targetWing: "target", targetRoom: "room-b",
            label: "caller clock tunnel", addedBy: "verb-tests"), now: Self.writeInstant)
        #expect(tunnel.filedAt == Self.writeInstant)
        let stored = try #require(try await estate.getTunnel(id: tunnel.id))
        #expect(stored.filedAt == Self.writeInstant)
    }
}
