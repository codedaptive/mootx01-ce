import Foundation
import Testing
import GeniusLocusKit
import IntellectusLib
import SubstrateTypes
@testable import NeuronKit

// MARK: - Capturing sink (local to this file)

/// Records every received StatSample. Thread-safe via NSLock.
private final class CapturingSink: StatsSink, @unchecked Sendable {
    private let lock = NSLock()
    private var _samples: [StatSample] = []

    func receive(_ sample: StatSample) {
        lock.lock(); defer { lock.unlock() }
        _samples.append(sample)
    }

    var samples: [StatSample] {
        lock.lock(); defer { lock.unlock() }
        return _samples
    }
}

/// Restore global Intellectus state to (disabled, NoOpSink).
private func resetIntellectus() {
    Intellectus.setEnabled(false)
    Intellectus.install(sink: NoOpSink.shared)
}

/// The estate identity the Think tests pin, as uppercase hyphenated text. This is
/// the rendering `UUID.uuidString` produces, and the S-57 ruling fixes it for estate
/// ids in NeuronKit Think events and emission tags. The Rust port must render the
/// same text.
private let pinnedEstateText = "6BA7B810-9DAD-11D1-80B4-00C04FD430C8"

/// Records adapter writes and returns a stored proposal with an ID distinct from its target.
private actor DreamingAdapterWrites {
    nonisolated let estateUUID: UUID
    private(set) var proposals: [Proposal] = []
    private(set) var proposeInstants: [Date] = []
    private(set) var diaryEntries: [DiaryEntry] = []
    private(set) var diaryInstants: [Date] = []
    private(set) var dreamedCandidates: [DreamedTunnelCandidate] = []

    init(estateUUID: UUID) {
        self.estateUUID = estateUUID
    }

    nonisolated func makeSink() -> EstateDreamingSink {
        EstateDreamingSink(
            estateUUID: estateUUID,
            propose: { frame, now in await self.storeProposal(frame, now: now) },
            addDiaryEntry: { entry, now in await self.storeDiaryEntry(entry, now: now) },
            pruneRecallTraces: { _ in 0 },
            retireTunnel: { _, _, _ in },
            writeDreamedTunnels: { candidates, _, _, _ in await self.storeDreamedCandidates(candidates) },
            appendStartMarker: { _, _ in },
            appendEndMarker: { _, _ in }
        )
    }

    private func storeDreamedCandidates(_ candidates: [DreamedTunnelCandidate]) -> DreamedTunnelReport {
        dreamedCandidates.append(contentsOf: candidates)
        return DreamedTunnelReport(outcomes: [])
    }

    private func storeProposal(_ frame: ProposeFrame, now: Date) -> Proposal {
        proposeInstants.append(now)
        let stored = Proposal(
            id: "stored-proposal-\(proposals.count + 1)",
            targetRowID: frame.target,
            justification: frame.justification,
            latticeAnchor: .udc("547"),
            filedAt: Date(timeIntervalSince1970: 1_700_000_000)
        )
        proposals.append(stored)
        return stored
    }

    private func storeDiaryEntry(_ entry: DiaryEntry, now: Date) {
        diaryInstants.append(now)
        diaryEntries.append(entry)
    }
}

/// Tests the sink's forwarding and telemetry through injected estate writes.
@Suite("EstateDreamingSink — production adapter integration")
struct EstateDreamingSinkTests {

    private let testNow = Date(timeIntervalSince1970: 1_000_000)

    // MARK: - § 2  recordCycleDiary forwarding

    @Test("recordCycleDiary creates a real DiaryEntry via addDiaryEntry")
    func recordCycleDiaryCreatesRealEntry() async throws {
        let writes = DreamingAdapterWrites(estateUUID: try #require(UUID(uuidString: pinnedEstateText)))
        let sink = writes.makeSink()
        // The sink forwards the daemon's empty embeddingModelID unchanged to GLK.
        let entry = DiaryEntry(
            agentName: "dreaming-daemon",
            entry: "dreaming cycle 1: considered 2, proposed 1, suppressed 0, below-threshold 0",
            topic: "dreaming-cycle",
            wing: "wing_dreaming-daemon",
            room: "diary",
            filedAt: Date(timeIntervalSince1970: 900_000),
            embeddingModelID: ""
        )
        try await sink.recordCycleDiary(entry, now: testNow)
        #expect(await writes.diaryInstants == [Date(timeIntervalSince1970: 1_000_000)])
        let entries = await writes.diaryEntries
        #expect(entries.count == 1)
        let stored = try #require(entries.first)
        #expect(stored.agentName == "dreaming-daemon")
        #expect(stored.topic == "dreaming-cycle")
        #expect(stored.wing == "wing_dreaming-daemon")
    }

    // MARK: - § 5  Think-event emission (TEL-02)

    // propose() must emit exactly one StatSample.event(.think) via Intellectus
    // after a successful write. Acquires the process-wide lock to prevent races
    // with concurrent telemetry tests that share the Intellectus singleton.
    @Test("propose emits a StatSample.event(.think) via Intellectus — TEL-02")
    func propose_emits_think_event() async throws {
        let writes = DreamingAdapterWrites(estateUUID: try #require(UUID(uuidString: pinnedEstateText)))
        let sink = writes.makeSink()
        let frame = ProposeFrame(
            target: "drawer-a",
            kind: .miningPattern,
            justification: "tel-02 think-event test"
        )
        let capturingSink = CapturingSink()

        try await withIntellectusLock {
            Intellectus.install(sink: capturingSink)
            Intellectus.setEnabled(true)
            defer { resetIntellectus() }

            try await sink.propose(frame, now: Date(timeIntervalSince1970: 1_700_000_000))

            // The fake write returns its stored row, not the target drawer's ID.
            let proposals = await writes.proposals
            let storedProposal = try #require(proposals.first,
                "propose must persist a Proposal row")

            // No estate filter: an estate-text mismatch must surface as the
            // estate assertion below, not as a missing event.
            let events = capturingSink.samples.filter {
                guard case .event = $0 else { return false }
                return true
            }
            #expect(events.count == 1,
                "propose must emit exactly one .event sample; got \(events.count)")
            guard let sample = events.first,
                  case let .event(kind, nounType, rowID, estate, _) = sample else {
                Issue.record("no .event sample emitted"); return
            }
            #expect(kind == .think, "event kind must be .think; got \(kind)")
            #expect(nounType == Int(NounType.proposal.rawValue),
                "nounType must be \(Int(NounType.proposal.rawValue)) (NounType.proposal); got \(nounType)")
            #expect(rowID == storedProposal.id,
                "rowID must equal stored proposal id \(storedProposal.id); got \(rowID)")
            // S-57: the estate text is uppercase hyphenated, 36 characters, and pinned.
            #expect(estate == pinnedEstateText,
                "estate must equal the pinned text \(pinnedEstateText); got \(estate)")
            #expect(estate.count == 36,
                "estate text must be 36 characters; got \(estate.count): \(estate)")
            #expect(estate.allSatisfy { !$0.isLowercase },
                "estate text must have no lowercase letters; got \(estate)")
        }
    }

    // propose(_:now:) stamps its think event with the caller's `now`. The
    // fixed clock is not wall time, so an adapter that reads Date() internally
    // cannot pass by coincidence.
    @Test("propose(_:now:) emits a think event whose ts is the caller's now")
    func proposeThinEventTimestampIsCallerNow() async throws {
        let writes = DreamingAdapterWrites(estateUUID: try #require(UUID(uuidString: pinnedEstateText)))
        let sink = writes.makeSink()
        let frame = ProposeFrame(
            target: "drawer-a",
            kind: .miningPattern,
            justification: "s2 think-event timestamp"
        )
        let fixedNow = Date(timeIntervalSince1970: 1_700_000_123)
        let capturingSink = CapturingSink()

        try await withIntellectusLock {
            Intellectus.install(sink: capturingSink)
            Intellectus.setEnabled(true)
            defer { resetIntellectus() }

            try await sink.propose(frame, now: fixedNow)
            #expect(await writes.proposeInstants == [Date(timeIntervalSince1970: 1_700_000_123)])

            let events = capturingSink.samples.filter {
                guard case let .event(_, _, _, estate, _) = $0 else { return false }
                return estate == pinnedEstateText
            }
            #expect(events.count == 1,
                "propose must emit exactly one .event sample; got \(events.count)")
            guard let sample = events.first,
                  case let .event(_, _, _, _, ts) = sample else {
                Issue.record("no .event sample emitted"); return
            }
            #expect(ts == fixedNow.timeIntervalSince1970,
                "think-event ts must equal the caller's now (\(fixedNow.timeIntervalSince1970)); got \(ts)")
        }
    }
}
