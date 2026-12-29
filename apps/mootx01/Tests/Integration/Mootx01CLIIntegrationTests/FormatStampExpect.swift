// FormatStampExpect.swift
//
// The checks every refused open shares.

#if os(macOS)
import Foundation
import SQLite3
import Testing
@_spi(Testing) import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import MootEstateOpen
@testable import MootInstallerCore
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

/// The checks every refused open shares.
enum FormatStampExpect {

    /// A refusal exits 1, prints `line` as one whole stderr line, and does not time out.
    /// A refusal that did not fire would enter the stdio server or the resident daemon.
    /// Used for a served refusal and for a refused mount alike.
    static func refused(_ run: MultiEstateMountRun, line: String) {
        #expect(!run.timedOut, "the run did not finish: a refusal that did not fire would enter the server")
        #expect(run.exit == 1, "a refused serve exits 1")
        #expect(run.stderr.components(separatedBy: "\n").contains(line),
                "stderr must carry the refusal line exactly; stderr was: \(run.stderr)")
    }

    /// A refusal whose text runs over several lines, such as the posture refusal. The whole
    /// `text` must appear in stderr. Exit 1 and no timeout are checked as in `refused(_:line:)`.
    static func refused(_ run: MultiEstateMountRun, text: String) {
        #expect(!run.timedOut, "the run did not finish: a refusal that did not fire would enter the server")
        #expect(run.exit == 1, "a refused serve exits 1")
        #expect(run.stderr.contains(text),
                "stderr must carry the refusal text exactly; stderr was: \(run.stderr)")
    }

    /// The estate is as it was before the open: the database bytes, the `-wal` sidecar
    /// (absent or without bytes), the `estate.json` bytes, and no new file except SQLite
    /// sidecars and `queue.sqlite`.
    static func untouched(_ record: EstateRecord, before: FormatStampSnapshot) throws {
        let after = try FormatStampSnapshot(record)
        #expect(after.database == before.database, "the estate database bytes changed under a refused open")
        #expect(after.manifest == before.manifest, "estate.json changed under a refused open")
        // SQLite removes a `-wal` when its last connection closes, after checkpointing it.
        // A refused open that closed cleanly leaves it absent. A `-wal` that still holds
        // bytes is a write the refusal did not checkpoint, which the bytes check above
        // would not see.
        let walLength = after.wal?.count ?? 0
        #expect(walLength == 0, "a refused open left a -wal of \(walLength) bytes beside the database")
        let unexpected = after.names.subtracting(before.names)
            .filter { !FormatStampSnapshot.isAllowedNewName($0) }
            .sorted()
        #expect(unexpected.isEmpty,
                "a refused open created files beyond the SQLite sidecars and queue.sqlite: \(unexpected)")
    }
}

#endif
