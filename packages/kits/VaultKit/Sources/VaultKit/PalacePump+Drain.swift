import Foundation
import OSLog
import QueueKit

extension PalacePump {
    // MARK: - Drain

    /// Drain the queue, writing each job's drawer to MemPalace and verifying
    /// it by `get_drawer` of the assigned id. Paces by `delayPerItem` between
    /// items. Each drained job is completed in the queue, so a re-drain after
    /// a crash only re-processes jobs still in `new/`.
    ///
    /// - Returns: one ``PalacePumpItemResult`` per drained job.
    public func drain() async throws -> [PalacePumpItemResult] {
        var results: [PalacePumpItemResult] = []
        // drainAvailable claims all currently-waiting jobs; loop until empty so
        // a large estate (many pages) fully drains.
        while true {
            let claimed = try await queue.drain(limit: QueueClaim.defaultBatchLimit)
            if claimed.isEmpty { break }
            for (job, _) in claimed {
                let result = try await processJob(job)
                results.append(result)
                // Mark the job terminal so it is not re-processed on a resume.
                // A successful write is `.done`; a write that returned no
                // drawer_id is `.blocked` (terminal, but flagged as failed).
                try await queue.reply(
                    to: job.id,
                    status: result.drawerID == nil ? .blocked : .done,
                    artifacts: result.drawerID.map { [ArtifactRef.filePath($0)] } ?? []
                )
                if delayPerItem > 0 {
                    try? await Task.sleep(nanoseconds: UInt64(delayPerItem * 1_000_000_000))
                }
            }
        }
        return results
    }

    /// Write one job's drawer and verify it. Pure transport + parse; the args
    /// were fully built at enqueue time.
    private func processJob(_ job: Job) async throws -> PalacePumpItemResult {
        let decoded = try JSONDecoder().decode(PumpJobPayload.self, from: job.payload)
        let args = decoded.args
        let writeResult = try await client.callTool("mempalace_add_drawer", arguments: [
            "wing": args.wing,
            "room": args.room,
            "content": args.content,
            "source_file": args.sourceFile,
            "added_by": args.addedBy,
        ])
        let drawerID: String
        do {
            drawerID = try PalaceResponseParsing.parseAddDrawerID(textBlocks: writeResult.textBlocks)
        } catch {
            Self.log.error("add_drawer for '\(args.sourceFile, privacy: .public)' returned no drawer_id")
            return PalacePumpItemResult(sourceKey: args.sourceFile, drawerID: nil, verified: false)
        }
        // Verify by round-trip fetch, by id rather than search.
        let verified = await verify(drawerID: drawerID, expectedContent: args.content)
        return PalacePumpItemResult(sourceKey: args.sourceFile, drawerID: drawerID, verified: verified)
    }

    /// Fetch the drawer by id and confirm the content the pump wrote came
    /// back verbatim. Any error or mismatch is a failed verification (never a
    /// thrown error — a non-verifying drawer is recorded, not fatal).
    private func verify(drawerID: String, expectedContent: String) async -> Bool {
        do {
            let fetchResult = try await client.callTool("mempalace_get_drawer", arguments: [
                "drawer_id": drawerID,
            ])
            let fetched = try PalaceResponseParsing.parseGetDrawer(textBlocks: fetchResult.textBlocks)
            return fetched.drawerID == drawerID && fetched.content == expectedContent
        } catch {
            return false
        }
    }
}
