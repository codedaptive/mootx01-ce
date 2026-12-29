// Proves the skip line separates private mount details from the public reason.
// Unified-log privacy markers themselves cannot be observed from a test.

import Foundation
import Testing
@testable import AriaResident

@Suite("Mount skip log line")
struct MountSkipLogLineTests {
    static let cases: [(provenance: MountProvenance?, privateMount: String, privateAction: String, text: String)] = [
        (
            .recorded(name: "work"),
            "work",
            "; run `mootx01 db unmount work`",
            "mootx01 serve: mount 'work' skipped: estate 3f2504e0-4f89-11d3-9a0c-0305e82c3301 is already served; an estate is served once; run `mootx01 db unmount work`."
        ),
        (
            .commandLine(argument: "/Users/alice/estates/secret.moot", position: 2),
            "#2 /Users/alice/estates/secret.moot",
            "; remove `--mount #2 /Users/alice/estates/secret.moot` from the command",
            "mootx01 serve: mount '#2 /Users/alice/estates/secret.moot' skipped: estate 3f2504e0-4f89-11d3-9a0c-0305e82c3301 is already served; an estate is served once; remove `--mount #2 /Users/alice/estates/secret.moot` from the command."
        ),
        (
            .recordedAndCommandLine(name: "work", argument: "/Users/alice/estates/secret.moot", position: 1),
            "work",
            "; run `mootx01 db unmount work` and remove `--mount #1 /Users/alice/estates/secret.moot` from the command",
            "mootx01 serve: mount 'work' skipped: estate 3f2504e0-4f89-11d3-9a0c-0305e82c3301 is already served; an estate is served once; run `mootx01 db unmount work` and remove `--mount #1 /Users/alice/estates/secret.moot` from the command."
        ),
        (
            nil,
            "3f2504e0-4f89-11d3-9a0c-0305e82c3301",
            "",
            "mootx01 serve: mount '3f2504e0-4f89-11d3-9a0c-0305e82c3301' skipped: estate 3f2504e0-4f89-11d3-9a0c-0305e82c3301 is already served; an estate is served once."
        ),
    ]

    @Test(arguments: cases)
    func logLineSeparatesPrivateDetails(
        row: (provenance: MountProvenance?, privateMount: String, privateAction: String, text: String)
    ) throws {
        let uuid = try #require(UUID(uuidString: "3F2504E0-4F89-11D3-9A0C-0305E82C3301"))
        let skip = MountSkip(estateUUID: uuid, provenance: row.provenance, reason: .repeatsMount)
        let line = skip.logLine

        #expect(line.privateMount == row.privateMount)
        #expect(line.privateAction == row.privateAction)
        #expect(line.publicReason == "estate 3f2504e0-4f89-11d3-9a0c-0305e82c3301 is already served; an estate is served once")
        #expect(!line.publicReason.contains("/"))
        #expect(line.text == row.text)
    }
}
