import Foundation
import LocusKit
import GeniusLocusKit

// JsonImportBridge.importSeedWindow, the part of a seed import that runs under the estate's
// import exclusion: resume check, windowed write, subjects, relationship pass.
extension JsonImportBridge {

    /// Runs phases 3–6 of a seed import into `handle`: the occupied-lineage lookup and resume
    /// check, the frame build, the windowed bulk write with its progress ticks, subject
    /// attribution, and the relationship pass with its deferred fact-vector batch.
    ///
    /// The caller holds `EstateImportExclusion` for `handle.estateUUID` for the whole call;
    /// this function takes no lock.
    ///
    /// - Returns: the report with every field set except `enqueuedForEncode` and `seedSha256`,
    ///   and `processed`, the count of records already present or written, for the caller's
    ///   final progress tick.
    func importSeedWindow(
        file: JsonSeedFile,
        into handle: EstateHandle,
        defaultWing: String?,
        now: Date,
        progress: VaultProgress?,
        mode: EncodeSpeed,
        windowSize: Int
    ) async throws -> (report: JsonImportReport, processed: Int) {
        // Phase 3 — ONE lookup of the seed's own lineages. Records the
        // estate already holds exactly as the seed says are skipped; any
        // other overlap is a hard error before any write.
        let occupied = try await occupiedLineageIDs(
            handle: handle, among: Self.seedLineageIDs(file: file))
        let present = try await presentRecords(
            file: file, handle: handle, occupied: occupied.lineageIDs, defaultWing: defaultWing)

        // Declare the encode SPEED before any encode work is enqueued — SPEED
        // only, the write strategy is fixed.
        await kit.setEncodeSpeed(mode, for: handle)

        var report = JsonImportReport()
        report.seedName = file.name
        report.drawersAlreadyPresent = present.count

        // Phase 4 — pure frame build in file order, for the records still
        // to write.
        let toWrite = file.records.filter { present[$0.id] == nil }
        let frames = Self.buildFrames(records: toWrite, defaultWing: defaultWing)

        // Phase 5 — windowed bulk write: one transaction per window, report
        // bookkeeping advancing per COMMITTED window (a mid-import failure
        // reports only rows that actually landed). The
        // record-id → drawer map is built from the returned drawers, which
        // `captureBatch` yields in input order.
        var drawersByRecordID: [String: Drawer] = [:]
        drawersByRecordID.reserveCapacity(toWrite.count)
        // Records already present count as processed so progress reports the
        // seed's true total from the first tick.
        var processed = present.count
        let total = file.records.count
        var start = 0
        while start < frames.count {
            let end = min(start + windowSize, frames.count)
            let written = try await kit.captureBatch(handle, Array(frames[start..<end]), now: now)
            for (record, drawer) in zip(toWrite[start..<end], written) {
                drawersByRecordID[record.id] = drawer
                report.drawersWritten += 1
                processed += 1
                // The callback runs while the exclusion is held, so it must not start an
                // import into the same estate and wait for it: that import would wait on this one.
                if processed % 10 == 0 { progress?(processed, total) }
            }
            start = end
        }

        // Phase 5.5 — subject attribution: write import-v1 subjects for
        // records that carried an explicit subject in the seed file.
        // Records without a subject enter the estate's subject-debt queue
        // for AI backfill; their subject column stays NULL. A record already
        // present keeps its stored subject (the resume check proved it equals
        // the seed's); one whose subject the earlier run never got to write
        // is filled in now.
        for record in file.records {
            guard let subject = record.subject else { continue }
            if let existing = present[record.id] {
                if existing.subjectMissing {
                    _ = try await kit.setSubjectRepresentation(
                        in: handle,
                        drawerId: existing.drawerID,
                        subject: subject,
                        pipelineVersion: DrawerStore.subjectPipelineImportV1,
                        at: now)
                }
            } else {
                let drawer = drawersByRecordID[record.id]!
                _ = try await kit.setSubjectRepresentation(
                    in: handle,
                    drawerId: drawer.id,
                    subject: subject,
                    pipelineVersion: DrawerStore.subjectPipelineImportV1,
                    at: now)
            }
            report.subjectsProvided += 1
        }
        report.subjectsDebt = file.records.count - report.subjectsProvided

        // Every record's drawer id, written now or already present, keyed by
        // record id. Phase 6 resolves fact and tunnel endpoints through it.
        var drawerIDByRecordID = drawersByRecordID.mapValues(\.id)
        for (recordID, existing) in present { drawerIDByRecordID[recordID] = existing.drawerID }
        report.drawerIDByRecordID = drawerIDByRecordID

        try await importSeedRelationships(
            file: file, into: handle, present: present, drawersByRecordID: drawersByRecordID,
            drawerIDByRecordID: drawerIDByRecordID, now: now, report: &report)
        return (report, processed)
    }
}
