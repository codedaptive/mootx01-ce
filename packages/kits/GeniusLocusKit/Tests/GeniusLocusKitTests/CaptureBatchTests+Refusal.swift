// CaptureBatchTests+Refusal.swift
// CaptureBatchTests: refused-update receipt cases, R-205 (suite declared in CaptureBatchTests.swift).

import Testing
import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension CaptureBatchTests {
    // MARK: - Refused-update receipt (R-205)

    /// A frame for the refusal fixture. Explicit udc "004" skips the classify
    /// step, so the anchor the test sets is the anchor that is stored. Every
    /// frame in the fixture shares one room: LocusKit creates wing and room
    /// nodes outside the batch transaction, so a new room would write a row
    /// even when the batch is refused.
    private func refusalFrame(_ content: String, lineage: UUID) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: "capture-batch-refusal",
            latticeAnchor: .udc("004"),
            addedBy: "capture-batch-tests",
            embeddingModelID: "test-model-v1",
            lineageID: lineage
        )
    }

    /// Opens an estate holding one drawer forced to `pending`, the state the
    /// supersede gate refuses. No public verb sets `pending` directly, so the
    /// fixture writes the state bits (bits 0-5 of `adjectiveBitmap`) straight
    /// into the row store, as the LocusKit cascade fixtures do. The read-back
    /// check confirms the fixture took before any refusal is asserted.
    private func openEstateWithPendingPredecessor() async throws -> (GeniusLocusKit, EstateHandle, Drawer) {
        let (kit, handle) = try await openEstate()
        let filed = try await kit.capture(handle, refusalFrame("pending predecessor", lineage: UUID()), now: Self.writeInstant)
        let registered = await kit.storages[handle]
        let storage = try #require(registered)
        let bitmap = (filed.adjectiveBitmap & ~Int64(63)) | Int64(State.pending.rawValue)
        _ = try await storage.rowStore.update(
            table: "drawers",
            values: ["adjectiveBitmap": .bitmap(bitmap)],
            where: .eq(Column(table: "drawers", name: "id"), .text(filed.id)))
        let reread = try await kit.allDrawers(in: handle)
        let predecessor = try #require(reread.first(where: { $0.id == filed.id }))
        #expect((predecessor.adjectiveBitmap & 63) == Int64(State.pending.rawValue),
                "fixture: the predecessor must read back as pending")
        return (kit, handle, predecessor)
    }

    /// The refused batch: a valid first item, then a successor of the pending
    /// predecessor. Only the second item is refused, so a rollback has a
    /// committed-looking insert to undo.
    private func batchWithPendingSuccessor(_ predecessor: Drawer) -> [CaptureFrame] {
        [
            refusalFrame("earlier item", lineage: UUID()),
            refusalFrame("pending successor", lineage: predecessor.lineageID),
        ]
    }

    /// Asserts the R-205 refusal shape: a `VerbError.disciplineViolation` that
    /// names the verb, carries LocusKit's raw belief states unchanged (pending
    /// 1 to superseded 16), and keeps the gate text as its reason.
    private func expectTypedPendingRefusal(_ error: Error, verb: String) {
        guard let verbError = error as? VerbError else {
            Issue.record("\(verb): expected VerbError.disciplineViolation, got \(type(of: error)): \(error)")
            return
        }
        guard case .disciplineViolation(let gotVerb, let from, let to, let reason) = verbError else {
            Issue.record("\(verb): expected disciplineViolation, got \(verbError)")
            return
        }
        #expect(gotVerb == verb)
        #expect(from == State.pending.rawValue)
        #expect(to == State.superseded.rawValue)
        #expect(reason.contains("illegal state transition: pending --supersede-->"))
    }

    /// A supersede refused inside a batch must surface as the typed
    /// `VerbError.disciplineViolation`, the same case single capture returns.
    /// A bare `LocusKitError` reaching the caller is the defect this pins.
    @Test
    func captureBatchRefusalSurfacesTypedDisciplineViolation() async throws {
        let (kit, handle, predecessor) = try await openEstateWithPendingPredecessor()
        defer { Task { try? await kit.close(handle) } }

        do {
            _ = try await kit.captureBatch(handle, batchWithPendingSuccessor(predecessor), now: Self.writeInstant.addingTimeInterval(1))
            Issue.record("captureBatch must refuse a supersede of a pending predecessor")
        } catch {
            expectTypedPendingRefusal(error, verb: "captureBatch")
        }
    }

    /// Control for the fixture: single `capture` of a successor to the same
    /// pending predecessor returns the typed case through the verb's remap. If
    /// this test is green and the batch test is red, the difference is the
    /// batch path, not the fixture.
    @Test
    func singleCaptureRefusalSurfacesTypedDisciplineViolation() async throws {
        let (kit, handle, predecessor) = try await openEstateWithPendingPredecessor()
        defer { Task { try? await kit.close(handle) } }

        do {
            _ = try await kit.capture(handle, refusalFrame("pending successor", lineage: predecessor.lineageID), now: Self.writeInstant.addingTimeInterval(1))
            Issue.record("capture must refuse a supersede of a pending predecessor")
        } catch {
            expectTypedPendingRefusal(error, verb: "capture")
        }
    }

    /// A refused batch leaves the drawer rows (ids and bitmaps) and the audit
    /// trail unchanged. The first item is valid and is inserted before the
    /// refusal, so unchanged snapshots show that the transaction rolled back the
    /// whole batch, not just the refused item. Wing and room nodes are not
    /// compared: every frame reuses the predecessor's room, so none is created.
    @Test
    func captureBatchRefusalWritesNothing() async throws {
        let (kit, handle, predecessor) = try await openEstateWithPendingPredecessor()
        defer { Task { try? await kit.close(handle) } }

        let drawersBefore = try await kit.allDrawers(in: handle).sorted { $0.id < $1.id }
        let auditBefore = try await kit.auditEvents(handle, after: nil, limit: 10_000).map(\.eventID)

        var refused = false
        do {
            _ = try await kit.captureBatch(handle, batchWithPendingSuccessor(predecessor), now: Self.writeInstant.addingTimeInterval(1))
        } catch {
            refused = true
        }
        #expect(refused, "the batch must be refused, or the snapshots below prove nothing")

        let drawersAfter = try await kit.allDrawers(in: handle).sorted { $0.id < $1.id }
        let auditAfter = try await kit.auditEvents(handle, after: nil, limit: 10_000).map(\.eventID)
        #expect(drawersAfter.map(\.id) == drawersBefore.map(\.id),
                "a refused batch must insert no drawer")
        #expect(drawersAfter.map(\.adjectiveBitmap) == drawersBefore.map(\.adjectiveBitmap),
                "a refused batch must not change any drawer's bitmap")
        #expect(auditAfter == auditBefore,
                "a refused batch must append no audit event")
    }
}
