// IngestJob.swift
//
// The Corpus ingest queue's work item.

import Foundation
import QueueKit
import SubstrateTypes

/// The work item the corpus ingest queue carries: everything the drain worker
/// needs to ingest one source into the corpus deterministically.
///
/// The corpus encodes under its own configured providers, so the payload carries only
/// `(sourceID, text, capturedAt)`: no estate UUID and no embedding-model tag. A plain
/// Codable value (no behavior) encoded into QueueKit's opaque `Job.payload`. The JSON
/// field names (`sourceID`, `text`, `capturedAtISO8601`) are the cross-port wire
/// contract, so the Rust serde fields must match them exactly.
struct IngestJob: Sendable, Codable, Hashable {
    /// The stable source identifier (drawer id in the GLK context), used as
    /// `sourceID` for `ingest` so BM25/vector hits hydrate back to it.
    let sourceID: String
    /// The verbatim text to encode.
    let text: String
    /// The capture instant, ISO8601. Passed back into `ingest(now:)` so vector
    /// filing timestamps reproduce capture time, not the later drain time.
    let capturedAtISO8601: String

    /// Build an IngestJob from a source's fields.
    init(sourceID: String, text: String, capturedAt: Date) {
        self.sourceID = sourceID
        self.text = text
        self.capturedAtISO8601 = Self.makeISO8601().string(from: capturedAt)
    }

    /// The capture instant decoded back from `capturedAtISO8601`, or the Unix
    /// epoch if the stored string is unparseable (defensive — a malformed
    /// timestamp must not crash the worker; epoch keeps ingest deterministic).
    var capturedAt: Date {
        Self.makeISO8601().date(from: capturedAtISO8601) ?? Date(timeIntervalSince1970: 0)
    }

    /// A fresh ISO8601 formatter. `internetDateTime` + fractional seconds so
    /// sub-second capture instants round-trip exactly. Built per call rather
    /// than cached as a static: `ISO8601DateFormatter` is not `Sendable`, so a
    /// shared mutable static would break strict concurrency; encode/decode here
    /// is not hot (one call per enqueue/drain).
    private static func makeISO8601() -> ISO8601DateFormatter {
        let f = ISO8601DateFormatter()
        f.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        return f
    }

    /// Encode this payload into a QueueKit `Job` ready to `send`.
    func toJob(streamID: StreamID, submittedAt: HLC, priority: Int = 50) throws -> Job {
        let data = try JSONEncoder().encode(self)
        return Job(
            id: JobID.generate(),
            streamID: streamID,
            submittedAt: submittedAt,
            priority: priority,
            payload: data
        )
    }

    /// Decode an IngestJob back from a drained QueueKit `Job`.
    static func from(job: Job) throws -> IngestJob {
        try JSONDecoder().decode(IngestJob.self, from: job.payload)
    }
}
