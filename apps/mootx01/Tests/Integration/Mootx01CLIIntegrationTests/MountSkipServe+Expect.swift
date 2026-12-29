// MountSkipServe+Expect.swift
//
// The shared checks of the multi-estate mount tests: a skipped mount's files left as they
// were, and a serve that skipped a mount and carried on.

#if os(macOS)
import Foundation
import Testing
import GeniusLocusKit
@testable import mootx01

extension MountSkipServe {

    /// The files this zone writes for a mount it opens, as they were: `estate.json` (the
    /// manifest refresh) and the `-wal` sidecar (absent or empty, so the mount's connection
    /// was closed). The database bytes are not compared: for an estate the kit already holds,
    /// `GeniusLocusKit.open` runs `LocusKit.Estate.open` before it refuses the duplicate, and
    /// that open can write the database.
    static func expectManifestAndWALUntouched(_ record: EstateRecord, before: FormatStampSnapshot) throws {
        let after = try FormatStampSnapshot(record)
        #expect(after.manifest == before.manifest, "estate.json changed for a skipped mount")
        let walLength = after.wal?.count ?? 0
        #expect(walLength == 0, "a skipped mount left a -wal of \(walLength) bytes beside its database")
    }

    /// The checks every serve that skipped a mount and carried on shares: it finished, exit
    /// 0, the skip line is one whole stderr line, each skip line on stderr was also written
    /// as a warning-level platform-log entry (and nothing else was) whose private field is the
    /// line byte for byte and whose public text is the line with the skipped mount's own paths
    /// (`paths`) and then every path-shaped word redacted, nothing was fatal, and
    /// the resident was handed exactly `served`, by name, in order.
    static func expectCarriedOn(_ run: MultiEstateMountRun, roster: [ServedEstate]?,
                                skip line: String, paths: [String], served: [String]) {
        #expect(!run.timedOut, "the run did not finish; stderr was: \(run.stderr)")
        #expect(run.exit == 0, "a skipped mount does not change the exit status; stderr was: \(run.stderr)")
        let lines = run.stderr.components(separatedBy: "\n")
        #expect(lines.contains(line), "the mount is reported with the skip line; stderr was: \(run.stderr)")
        let skipLines = lines.filter { $0.hasPrefix("mootx01 serve: mount '") }
        #expect(run.platformLog == skipLines.map {
                    .init(level: .warning, publicMessage: ServeMounts.publicLogText($0, privatePaths: paths),
                          privateMessage: $0)
                },
                "each skip line is also a warning-level platform-log entry: the line as its private field, its redacted text public; the platform log was \(run.platformLog), stderr was: \(run.stderr)")
        #expect(run.platformLog.allSatisfy { !$0.publicMessage.contains("/") },
                "no path reaches the public text of a platform-log entry: \(run.platformLog)")
        #expect(!run.stderr.contains("serve fatal"), "a skipped mount is not fatal; stderr was: \(run.stderr)")
        #expect(roster?.map(\.name) == served,
                "the resident serves \(served); it was handed \(String(describing: roster?.map(\.name)))")
    }
}
#endif
