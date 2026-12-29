import AriaMCP
import ServingLib
import Foundation
import Testing
@testable import MootIntentCore

// MARK: - Heavy-verb drain feed
//
// The progress feed reads `moot_drain_status` through the same tools/call seam
// every caller uses. The server answers with the ARIA v2 envelope: one compact
// text line, and a `structuredContent` block whose `data.drains` array holds one
// entry per drain lane. Each fixture below is built with `AriaV2Envelope.success`,
// so its shape is the shape the dispatcher emits, and the core is driven only
// through `HeavyVerbCore.drainSnapshots(caller:)` and `HeavyVerbCore.outstandingWork(_:)`.

private let estateUUID = "7d1c2a4e-5b8f-4e3a-9c6d-2f1a0b9e8d7c"

/// Builds one drain lane entry in the server's shape. `pending` is omitted when nil,
/// so a lane without the field can be expressed.
private func lane(
    _ name: String,
    state: String,
    pending: Int64?,
    detail: String? = nil,
    rejected: Int64? = nil
) -> JSONValue {
    var object: [String: JSONValue] = [
        "name": .string(name),
        "state": .string(state),
    ]
    if let pending { object["pending"] = .integer(pending) }
    if let detail { object["detail"] = .string(detail) }
    if let rejected { object["rejected"] = .integer(rejected) }
    return .object(object)
}

/// The tools/call result the core receives for a drain-status reply carrying `drains`:
/// the compact text line and the structured block, both taken from the server's envelope.
private func drainStatusResult(drains: [JSONValue], isError: Bool = false) -> IntentCallResult {
    let envelope = AriaV2Envelope.success(
        tool: "moot_drain_status",
        effect: .read,
        data: .object(["drains": .array(drains)]),
        compactText: "moot_drain_status completed for estate \(estateUUID).")
    let text = envelope.objectValue?["content"]?.arrayValue?.first?
        .objectValue?["text"]?.stringValue ?? ""
    let structured = envelope.objectValue?["structuredContent"]
    return IntentCallResult(text: text, structured: structured, isError: isError)
}

/// A caller that answers every tool call with one fixed result.
private actor DrainStatusCaller: MootToolCalling {
    private let result: IntentCallResult

    init(result: IntentCallResult) {
        self.result = result
    }

    func callTool(_ name: String, arguments: [String: JSONValue]) async -> IntentCallResult {
        result
    }
}

@Suite("Core heavy-verb drain feed")
struct DefectsCoreHeavyVerbTests {

    @Test("drain lanes come back in server order with their name, draining state and pending count")
    func drainLanesFromStructuredRows() async {
        let caller = DrainStatusCaller(result: drainStatusResult(drains: [
            lane("corpus_encode", state: "draining", pending: 41, detail: "encoded_chunks: 7"),
            lane("fact_extract", state: "idle", pending: 0, rejected: 3),
        ]))
        let snapshots = await HeavyVerbCore.drainSnapshots(caller: caller)

        #expect(snapshots.map(\.name) == ["corpus_encode", "fact_extract"])
        #expect(snapshots.map(\.isDraining) == [true, false])
        #expect(snapshots.map(\.pending) == [41, 0])
        #expect(HeavyVerbCore.outstandingWork(snapshots) == 41)
    }

    @Test("a draining lane with nothing pending still counts as one unit of outstanding work")
    func drainingLaneWithNothingPendingCountsOnce() async {
        let caller = DrainStatusCaller(result: drainStatusResult(drains: [
            lane("corpus_encode", state: "draining", pending: 0),
        ]))
        let snapshots = await HeavyVerbCore.drainSnapshots(caller: caller)

        #expect(snapshots.map(\.name) == ["corpus_encode"])
        #expect(snapshots.map(\.isDraining) == [true])
        #expect(HeavyVerbCore.outstandingWork(snapshots) == 1)
    }

    @Test("an empty drain list yields no snapshots and no outstanding work")
    func emptyDrainListYieldsNothing() async {
        let caller = DrainStatusCaller(result: drainStatusResult(drains: []))
        let snapshots = await HeavyVerbCore.drainSnapshots(caller: caller)

        #expect(snapshots.isEmpty)
        #expect(HeavyVerbCore.outstandingWork(snapshots) == 0)
    }

    @Test("a drain-status result without structured content yields no snapshots")
    func missingStructuredContentYieldsNothing() async {
        let result = IntentCallResult(
            text: "moot_drain_status completed for estate \(estateUUID).",
            structured: nil,
            isError: false)
        let snapshots = await HeavyVerbCore.drainSnapshots(caller: DrainStatusCaller(result: result))

        #expect(snapshots.isEmpty)
    }

    @Test("lanes with a missing or invalid field are skipped and the valid lanes around them are kept")
    func malformedLanesAreSkipped() async {
        let caller = DrainStatusCaller(result: drainStatusResult(drains: [
            // No pending field: skipped.
            lane("no_pending", state: "draining", pending: nil),
            // Valid, placed after a skipped lane so the skip cannot end the scan.
            lane("corpus_encode", state: "idle", pending: 5),
            // A state other than "draining" or "idle": skipped.
            lane("busy_lane", state: "busy", pending: 2),
            // A negative pending count: skipped.
            lane("negative_lane", state: "idle", pending: -1),
        ]))
        let snapshots = await HeavyVerbCore.drainSnapshots(caller: caller)

        #expect(snapshots.map(\.name) == ["corpus_encode"])
        #expect(snapshots.map(\.isDraining) == [false])
        #expect(snapshots.map(\.pending) == [5])
        #expect(HeavyVerbCore.outstandingWork(snapshots) == 5)
    }

    @Test("a refused drain-status call yields no snapshots, even when the envelope carries lanes")
    func refusedDrainStatusYieldsNothing() async {
        let caller = DrainStatusCaller(result: drainStatusResult(drains: [
            lane("corpus_encode", state: "draining", pending: 41),
        ], isError: true))
        let snapshots = await HeavyVerbCore.drainSnapshots(caller: caller)

        #expect(snapshots.isEmpty)
    }

    // Allow-list: only corpus_encode gates the Progress count. retrain_basis is paid
    // by the resident worker, not by this feed, so its pending work must not hold the
    // feed open. The lane is still listed, so the feed can show it.
    @Test("retrain_basis draining with pending work is listed in the feed but does not count toward outstanding work")
    func retrainBasisAloneYieldsNoOutstandingWork() async {
        let caller = DrainStatusCaller(result: drainStatusResult(drains: [
            lane("retrain_basis", state: "draining", pending: 1),
        ]))
        let snapshots = await HeavyVerbCore.drainSnapshots(caller: caller)

        #expect(snapshots.map(\.name) == ["retrain_basis"])
        #expect(HeavyVerbCore.outstandingWork(snapshots) == 0)
    }

    // Allow-list: retrain_basis and dreaming sit beside corpus_encode and must not add
    // to it. The total is the corpus_encode pending count alone.
    @Test("pending work on retrain_basis and dreaming is excluded, leaving only the corpus_encode count")
    func onlyCorpusEncodeCountsTowardOutstandingWork() async {
        let caller = DrainStatusCaller(result: drainStatusResult(drains: [
            lane("retrain_basis", state: "draining", pending: 1),
            lane("corpus_encode", state: "draining", pending: 7),
            lane("dreaming", state: "draining", pending: 3),
        ]))
        let snapshots = await HeavyVerbCore.drainSnapshots(caller: caller)

        #expect(snapshots.map(\.name) == ["retrain_basis", "corpus_encode", "dreaming"])
        #expect(HeavyVerbCore.outstandingWork(snapshots) == 7)
    }

    // Allow-list, not deny-list: a lane name the feed does not know never gates, whether
    // it has pending work or is draining with nothing pending. The second lane is another
    // unknown name rather than corpus_encode, because a draining corpus_encode with nothing
    // pending counts one (see drainingLaneWithNothingPendingCountsOnce). The name check
    // proves both lanes parsed, so the zero is not an artifact of dropped lanes.
    @Test("unknown future lanes never gate outstanding work, even when draining with pending work")
    func unknownFutureLanesNeverGate() async {
        let caller = DrainStatusCaller(result: drainStatusResult(drains: [
            lane("future_signal", state: "draining", pending: 4),
            lane("future_probe", state: "draining", pending: 0),
        ]))
        let snapshots = await HeavyVerbCore.drainSnapshots(caller: caller)

        #expect(snapshots.map(\.name) == ["future_signal", "future_probe"])
        #expect(HeavyVerbCore.outstandingWork(snapshots) == 0)
    }
}
