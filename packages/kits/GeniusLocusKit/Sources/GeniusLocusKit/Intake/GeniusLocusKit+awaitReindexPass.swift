import CorpusKit
import Foundation

extension GeniusLocusKit {
    func awaitReindexPass(_ corpus: CorpusContentEngine, handle: EstateHandle) async throws {
        var lowestOutstanding = Int.max
        var lastProgress = Date()
        while true {
            let depth = (try? await corpus.ingestQueueDepth()) ?? (pending: 0, inFlight: 0)
            let outstanding = depth.pending + depth.inFlight
            if outstanding == 0 { break }
            if outstanding < lowestOutstanding {
                lowestOutstanding = outstanding
                lastProgress = Date()
            } else if Date().timeIntervalSince(lastProgress) >= self.reindexStallWindow {
                GLKLog.kit.warning(
                    "reindexMissing: encode queue made no progress for \(self.reindexStallWindow, privacy: .public)s with \(outstanding, privacy: .public) job(s) outstanding for estate \(handle.estateUUID, privacy: .public) — not waiting further; the jobs stay queued for the next drainer")
                break
            }
            try? await Task.sleep(nanoseconds: 200_000_000)
        }
    }
}
