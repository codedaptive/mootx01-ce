// codechi:test zut
import Testing
@testable import LocusKit

struct RoomMembersSkippedWarningTests {
    @Test(arguments: [
        (0, Optional<String>.none),
        (1, "1"),
        (3, "3"),
    ])
    func roomMembersSkippedWarningCounts(skipped: Int, expected: String?) throws {
        let warning = Estate.roomMembersSkippedWarning(skipped)
        if let expected {
            let message = try #require(warning)
            #expect(message.split(whereSeparator: { !$0.isNumber }).contains(Substring(expected)))
        } else {
            #expect(warning == nil)
        }
    }
}
