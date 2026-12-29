// FilesystemBackend+NewestSubmittedAt.swift
//
// FilesystemBackend's newestSubmittedAt: the newest submit stamp of one
// stream's jobs in new/, claim/ and cur/, read without moving a file.

import Foundation
import SubstrateTypes

extension FilesystemBackend {
    /// The greatest `submittedAt` among `stream`'s jobs in `new/`, `claim/`
    /// (a job between the two claim renames, still pending, as
    /// `pendingCount()` counts it) and `cur/`; nil when there are none.
    ///
    /// Reads the directories in the order a job moves through them, so a job
    /// moving forward during the read is seen at least once, never missed.
    /// A backward move is not covered: a concurrent `reclaimInFlight()` that
    /// moves a job from `cur/` (or `claim/`) to `new/` after `new/` was read
    /// hides that job from the read. A caller that needs an exact newest
    /// stamp holds its own lock around reclaim.
    /// A missing directory reads as empty; any other listing error throws
    /// `backendUnavailable`. A file gone between listing and reading is
    /// skipped (a job that moved forward is shown by a later directory; a job
    /// completed out of `cur/` has left the pending set), as is a file
    /// that does not decode; any other read error throws
    /// `backendUnavailable`, so an unreadable job never lowers the answer.
    /// No file moves; `done/` is not read.
    public func newestSubmittedAt(stream: StreamID) async throws -> HLC? {
        var newest: HLC?
        for dir in [newDir, claimDir, curDir] {
            for entry in try Self.frontierEntries(dir, probe: "newestSubmittedAt") {
                guard let data = try Self.readUnlessMoved(dir, entry),
                      let job = try? WireFormat.decoder.decode(Job.self, from: data),
                      job.streamID == stream
                else { continue }
                newest = max(newest ?? job.submittedAt, job.submittedAt)
            }
        }
        return newest
    }

    /// The bytes of `dir/entry`; nil when the file no longer exists.
    private static func readUnlessMoved(_ dir: URL, _ entry: String) throws -> Data? {
        do {
            return try Data(contentsOf: dir.appendingPathComponent(entry))
        } catch CocoaError.fileReadNoSuchFile {
            return nil
        } catch {
            throw QueueError.backendUnavailable(
                detail: "newestSubmittedAt read \(dir.lastPathComponent)/\(entry): \(error)")
        }
    }
}
