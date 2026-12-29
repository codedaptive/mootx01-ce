#if os(macOS)
import Testing
@testable import mootx01

@Suite("uninstall stops on an empty choice; a full purge goes on only when nothing was wired")
struct UninstallNoClientsStopTests {
    struct Row: Sendable {
        let wiredCount: Int
        let chosenCount: Int
        let purge: Bool
        let target: String?
        let line: String?
    }

    @Test("noClientsStop", arguments: [
        Row(wiredCount: 0, chosenCount: 0, purge: false, target: "cursor", line: "No clients selected."),
        Row(wiredCount: 0, chosenCount: 0, purge: true, target: "cursor", line: "No clients selected."),
        Row(wiredCount: 0, chosenCount: 1, purge: false, target: "cursor", line: nil),
        Row(wiredCount: 0, chosenCount: 0, purge: false, target: nil, line: "Nothing to uninstall — no wired clients found."),
        Row(wiredCount: 0, chosenCount: 0, purge: true, target: nil, line: nil),
        Row(wiredCount: 2, chosenCount: 0, purge: false, target: nil, line: "No clients selected."),
        Row(wiredCount: 2, chosenCount: 0, purge: true, target: nil, line: "No clients selected."),
        Row(wiredCount: 2, chosenCount: 1, purge: false, target: nil, line: nil),
        Row(wiredCount: 2, chosenCount: 2, purge: true, target: nil, line: nil),
    ])
    func noClientsStop(row: Row) {
        #expect(UninstallCommand.noClientsStop(
            wiredCount: row.wiredCount, chosenCount: row.chosenCount, purge: row.purge, target: row.target) == row.line)
    }
}
#endif
