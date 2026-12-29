// Pins that the transfer coordinator's exportPlan refuses hostile export file
// names (path traversal, separators, dot names, empty) with
// denied{input-malformed}. Integration: real temporary directories, an
// in-memory GeniusLocusKit estate and the real CommunityTransferCoordinator.
import Foundation
import GeniusLocusKit
import LocusKit
import MootCommunityDaemon
import Mootx01TestSupport
import Testing

@Suite("CommunityTransfer hostile export file names")
struct CommunityTransferHostileFileNameTests {

    // MARK: - exportPlan rejects path-traversal file names
    //
    // `validateFileName(_:relativeTo:)` checks the caller-supplied `fileName` at plan time,
    // because appendingPathComponent would let a name like "../../../etc/passwd" escape the
    // bookmark-granted directory. Rejections use these reasons:
    //   - empty name → denied{input-malformed}
    //   - name contains '/' or '\' → denied{input-malformed}
    //   - name == '.' or '..' → denied{input-malformed}
    //   - canonicalized result leaves the granted directory → denied{destination-forbidden}
    //
    // The same check runs at execute time (defense-in-depth). Both layers reject
    // the hostile name before any write to the export destination.

    @Test("F13-T1: exportPlan rejects path-traversal and invalid file names")
    func exportPlanRejectsHostileFileNames() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        // Populate the estate so exportPlan has at least one candidate.
        _ = try await scratch.kit.capture(
            scratch.handle,
            CaptureFrame(
                content: "Record for F13 path-traversal test",
                channel: .typed, room: "inbox",
                latticeAnchor: .udc("001"),
                addedBy: "test", embeddingModelID: "test",
                exportability: .public_
            ),
            now: transferDrawerCaptureInstant
        )

        let dirBookmark = Data(scratch.destDirURL.absoluteString.utf8)

        // Hostile file names that must each produce denied{input-malformed}.
        // These cover the five validation axes:
        //   1. Path components:  "../../../etc/passwd", "../evil"
        //   2. Embedded slash:   "subdir/evil.json", "a/b"
        //   3. Dot names:        "..", "."
        //   4. Empty:            ""
        //   5. Windows separator: "foo\\bar.json" (should fail even on macOS)
        let hostileNames: [String] = [
            "../../../etc/passwd",
            "../evil.json",
            "subdir/export.json",
            "a/b",
            "..",
            ".",
            "",
            "foo\\bar.json",
        ]

        for hostileName in hostileNames {
            let result = await coord.exportPlan(
                bookmark: dirBookmark,
                fileName: hostileName,
                scopeToken: "eligible-all",
                now: transferDrawerCaptureInstant
            )
            let outcome = structuredField(result, "outcome")
            #expect(
                outcome == "denied",
                "hostile fileName '\(hostileName)' must produce denied, got \(String(describing: outcome)) | full: \(result)"
            )
            let reason = structuredField(result, "reason")
            #expect(
                reason == "input-malformed",
                "hostile fileName '\(hostileName)' must have reason=input-malformed, got \(String(describing: reason))"
            )
        }
    }
}
