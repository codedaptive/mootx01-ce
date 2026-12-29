import Foundation
import MootProductIdentity
import OSLog
import QueueKit
import SubstrateTypes

// PalacePump.swift — the outbound data pump: MOOTx01's entire data model →
// MemPalace, over MemPalace's live MCP server.
//
// This is the live-transport sibling of `ExchangeAdapter`, which writes the JSON
// exchange document to disk. The pump's mechanisms:
//
//   Per-item args   PalacePumpMapping builds wing/room/content/source_file per NoteIR.
//   Write id        PalaceResponseParsing.parseAddDrawerID reads the assigned drawer_id
//                   from the add_drawer response.
//   Verify by id    Round-trip verification fetches get_drawer by the assigned id
//                   (MemPalace search has no stable id).
//   Resume          QueueKit is the checkpoint: each note is a Job, and a crash
//                   mid-run resumes from the queue's `new/`.
//   Pacing          A paced drain (delayPerItem) between writes.
//   Drift           PalaceDriftDetector diffs the live tools/list against the
//                   expected manifest BEFORE any write.
//
// ## Determinism
//
// The pump takes `now: @Sendable () -> Date` (the QueueKit HLC needs a clock);
// `enqueue(notes:)` reads it to stamp each job. `run(estate:kit:scope:now:)`
// takes its own `now: Date` for the estate projection's recall frames, so the
// stored clock only stamps jobs. No VaultKit code reads the wall clock directly:
// the projection's instant and the job stamps come from the caller. One instant
// is not injected: QueueKit stamps a job's completion HLC from `Date()` when the
// reply is recorded (a sanctioned infrastructure read, QueueKit SPEC I-8).
//
// ## Security posture
//
// `run(estate:kit:scope:now:)` projects the estate at `.exportable` by default, so
// only explicitly exportable drawers are pumped; broader scopes are opt-ins. The
// projection's recall admits secret-tier drawers (`.sensitivityAtMost(.secret)`);
// `DrawerMapping.export` then withholds them from every scope, after the filter
// chain, and counts them. That count is surfaced in the result for transparency.

/// Drives the outbound pump. Reads an estate's whole data model as `[NoteIR]`,
/// enqueues each as a QueueKit job (the checkpoint), then paced-drains the
/// queue, writing each note to MemPalace and verifying it by round-trip fetch.
public struct PalacePump: Sendable {

    let client: MCPStdioClient
    let queue: QueueKit
    /// Seconds to pause between item writes (the pacing knob).
    let delayPerItem: TimeInterval
    /// Injected clock (determinism rule); drives the QueueKit HLC.
    let now: @Sendable () -> Date
    /// The generator state each enqueue starts stamping its jobs from.
    let stampOrigin: HLCGenerator

    static let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "VaultKit")

    /// - Parameters:
    ///   - client: a connected ``MCPStdioClient`` bound to the MemPalace
    ///     server. The caller owns its lifecycle (connect before, disconnect
    ///     after).
    ///   - queue: the QueueKit instance whose root is the pump's checkpoint.
    ///     A filesystem-backed queue makes the run crash-resumable.
    ///   - delayPerItem: pacing pause between writes (default 0 — the caller
    ///     sets a positive value for a gentle background drain).
    ///   - now: the clock, injected at the boundary (determinism).
    public init(
        client: MCPStdioClient,
        queue: QueueKit,
        delayPerItem: TimeInterval = 0,
        now: @escaping @Sendable () -> Date
    ) {
        self.init(client: client, queue: queue, delayPerItem: delayPerItem, now: now,
                  stampOrigin: HLCGenerator(nodeID: 1))
    }

    /// As the public init, with the starting generator state the enqueues
    /// stamp from. Tests seed it near the end of the HLC range to reach the
    /// ``PalacePumpError/counterExhausted(_:)`` refusal.
    init(
        client: MCPStdioClient,
        queue: QueueKit,
        delayPerItem: TimeInterval = 0,
        now: @escaping @Sendable () -> Date,
        stampOrigin: HLCGenerator
    ) {
        self.client = client
        self.queue = queue
        self.delayPerItem = delayPerItem
        self.now = now
        self.stampOrigin = stampOrigin
    }
}
