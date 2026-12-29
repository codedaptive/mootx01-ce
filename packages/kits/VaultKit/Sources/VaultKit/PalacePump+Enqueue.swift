import Foundation
import QueueKit
import SubstrateTypes

extension PalacePump {
    // MARK: - Enqueue (the queue is the checkpoint)

    /// Enqueue every note as a QueueKit job whose payload is the canonical
    /// JSON of its `add_drawer` arguments. Returns the number enqueued. A
    /// crash after this point resumes from the queue, not from zero.
    ///
    /// The job payload is the FINAL write args (envelope already folded in),
    /// so a resumed drain needs neither the estate nor the IR — the queue
    /// holds everything required to complete the write.
    ///
    /// - Throws: ``PalacePumpError/counterExhausted(_:)`` when a job cannot
    ///   be stamped; the jobs enqueued before it stay queued.
    public func enqueue(notes: [NoteIR]) async throws -> Int {
        var generator = stampOrigin
        let nowMillis = EpochMillis.from(now())
        var count = 0
        for note in notes {
            let args = try PalacePumpMapping.makeArgs(for: note)
            let payload = try JSONEncoder().encode(PumpJobPayload(args: args))
            let stamp = try Self.stamp(&generator, now: nowMillis)
            let job = Job(
                id: JobID.generate(),
                streamID: pumpStreamID,
                submittedAt: stamp,
                payload: payload
            )
            try await queue.send(job)
            count += 1
        }
        return count
    }
}
