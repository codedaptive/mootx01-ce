import Foundation
import QueueKit
import SubstrateTypes

extension PalacePump {
    // MARK: - Four-noun pump (drawer / tunnel / KG fact / diary)
    //
    // The canonical path: the caller (the operator driver's EstateReader) injects
    // the full `[PalaceItem]` noun stream. The pump writes each item through the
    // per-noun PalacePumpMapping, verifies it by the noun's read tool, and
    // checkpoints it in QueueKit. The drift gate covers all four write tools and
    // the read tools, and runs first.

    /// Enqueue every ``PalaceItem`` as a QueueKit job whose payload is the
    /// fully-built MemPalace call (tool + native args, envelope already folded
    /// in) plus the noun and source id needed to verify the write. A crash
    /// after this point resumes from the queue. Returns the number enqueued.
    ///
    /// - Throws: ``PalacePumpError/counterExhausted(_:)`` when a job cannot
    ///   be stamped; the jobs enqueued before it stay queued.
    public func enqueueItems(_ items: [PalaceItem]) async throws -> Int {
        var generator = stampOrigin
        let nowMillis = EpochMillis.from(now())
        var count = 0
        for item in items {
            let call = try PalacePumpMapping.call(for: item)
            let payload = try JSONEncoder().encode(
                PalaceItemJobPayload(noun: item.noun, sourceID: item.sourceID, body: item.body, call: call))
            let stamp = try Self.stamp(&generator, now: nowMillis)
            let job = Job(
                id: JobID.generate(),
                streamID: pumpStreamID,
                submittedAt: stamp,
                payload: payload)
            try await queue.send(job)
            count += 1
        }
        return count
    }
}
