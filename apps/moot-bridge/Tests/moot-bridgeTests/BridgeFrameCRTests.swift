import Foundation
import Testing
@testable import moot_bridge

@Suite("moot-bridge client CR handling (stub backends)", .timeLimit(.minutes(1)))
struct BridgeFrameCRTests {

    @Test func crOnlyLineGetsNoReplyAndReachesNoBackend() async throws {
        let rig = try StubRig()
        defer { rig.tearDown() }

        let responses = try await rig.drive(["\r", "\r\r"])

        #expect(responses.isEmpty, "a CR-only line is skipped; got \(responses)")
        #expect(rig.linesReceivedByA().isEmpty)
        #expect(rig.linesReceivedByB().isEmpty)
    }

    @Test func crlfFrameIsForwardedWithoutCRAndAnswered() async throws {
        let rig = try StubRig()
        defer { rig.tearDown() }

        let request = #"{"jsonrpc":"2.0","id":5,"method":"initialize","params":{}}"#
        let responses = try await rig.drive([request + "\r"])

        try #require(responses.count == 1)
        #expect(responses[0]["id"] == JSONValue.number(5))
        #expect(responses[0]["result"]?["echo"] == JSONValue.number(5))
        #expect(!rig.rawBytesReceivedByA().contains(0x0D), "backend A must see no CR")
        #expect(rig.linesReceivedByA() == [request])
    }

    @Test(arguments: [
        (Data(#"{"jsonrpc":"2.0","id":3,"method":"initialize"}"#.utf8) + Data([0x0D]),
         [Data(#"{"jsonrpc":"2.0","id":3,"method":"initialize"}"#.utf8)]),
        (Data([0x61, 0x0D, 0x62, 0x0D, 0x0D]), [Data([0x61, 0x0D, 0x62])]),
        (Data([0x0D, 0x0D]), [Data]()),
        (Data(#"{"jsonrpc":"2.0","id":3,"method":"initialize"}"#.utf8),
         [Data(#"{"jsonrpc":"2.0","id":3,"method":"initialize"}"#.utf8)]),
    ] as [(Data, [Data])])
    func unterminatedFinalLineIsStrippedOfCR(tail: Data, expected: [Data]) async throws {
        let pipe = Pipe()
        try pipe.fileHandleForWriting.write(contentsOf: tail)
        try pipe.fileHandleForWriting.close()

        var buffer = Data()
        var lines: [BridgeServer.ClientLine] = []
        while let line = try await BridgeServer.nextLine(from: pipe.fileHandleForReading, buffer: &buffer) {
            lines.append(line)
        }

        #expect(lines == expected.map { .line($0) })
    }
}
