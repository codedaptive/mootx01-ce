#if os(macOS)
import Foundation
@testable import MootCommunityUI
import Testing

@Suite("Export panel name guard")
@MainActor
struct ExportPanelNameGuardTests {
    nonisolated static let directory = URL(fileURLWithPath: "/synthetic-exports", isDirectory: true)
    nonisolated static let cases: [(directory: URL?, filename: String, exists: Bool, accepted: String?, checked: [URL])] = [
        (directory, "report.moot", true, nil, [URL(fileURLWithPath: "/synthetic-exports/report.moot")]),
        (directory, "report.moot", false, "report.moot", [URL(fileURLWithPath: "/synthetic-exports/report.moot")]),
        (nil, "report.moot", true, nil, []),
        (directory, "sub/report.moot", true, nil, [URL(fileURLWithPath: "sub/report.moot", relativeTo: directory)]),
        (directory, "~/report.moot", true, nil, []),
        (directory, "~/\u{0301}x", true, nil, []),
        (directory, "~notes.moot", false, "~notes.moot", [URL(fileURLWithPath: "~notes.moot", relativeTo: directory)]),
    ]

    @Test("a name is accepted only when it resolves in a known folder to nothing there", arguments: cases)
    func acceptedFilename(row: (directory: URL?, filename: String, exists: Bool, accepted: String?, checked: [URL])) {
        var checked: [URL] = []
        let guardForPanel = ExportPanelNameGuard { url in
            checked.append(url)
            return row.exists
        }

        #expect(guardForPanel.acceptedFilename(row.filename, in: row.directory) == row.accepted)
        #expect(checked.map(\.path) == row.checked.map(\.path))
    }
}
#endif
