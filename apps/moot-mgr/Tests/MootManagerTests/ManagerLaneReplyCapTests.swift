import Foundation
import Testing
@testable import MootManager

private final class CountingBytes: AsyncSequence {
    typealias Element = UInt8
    private let bytes: [UInt8]
    private(set) var consumed = 0

    init(_ bytes: [UInt8]) { self.bytes = bytes }

    struct Iterator: AsyncIteratorProtocol {
        let sequence: CountingBytes
        mutating func next() async -> UInt8? {
            guard sequence.consumed < sequence.bytes.count else { return nil }
            let byte = sequence.bytes[sequence.consumed]
            sequence.consumed += 1
            return byte
        }
    }

    func makeAsyncIterator() -> Iterator { Iterator(sequence: self) }
}

@Suite
struct ManagerLaneReplyCapTests {
    @Test func limitIs16KiB() {
        #expect(ManagerLaneReplyCap.limit == 16_384)
    }

    @Test func exactlyLimitIsAccepted() async throws {
        let bytes = CountingBytes(Array(repeating: 0x61, count: 16_384))
        let result = try await ManagerLaneReplyCap.collect(bytes, expectedLength: 16_384)
        #expect(result == Data(repeating: 0x61, count: 16_384))
        #expect(bytes.consumed == 16_384)
    }

    @Test func overLimitStreamThrows() async {
        let bytes = CountingBytes(Array(repeating: 0x61, count: 16_385))
        await #expect(throws: ManagerLaneReplyCap.TooLarge()) {
            try await ManagerLaneReplyCap.collect(bytes, expectedLength: -1)
        }
    }

    @Test func overLimitExpectedLengthThrowsBeforeReading() async {
        let bytes = CountingBytes([0x61])
        await #expect(throws: ManagerLaneReplyCap.TooLarge()) {
            try await ManagerLaneReplyCap.collect(bytes, expectedLength: 16_385)
        }
        #expect(bytes.consumed == 0)
    }

    @Test func unknownLengthIsAccepted() async throws {
        let bytes = CountingBytes([0, 1, 2, 3, 4, 5, 6, 7, 8, 9])
        let result = try await ManagerLaneReplyCap.collect(bytes, expectedLength: -1)
        #expect(result == Data([0, 1, 2, 3, 4, 5, 6, 7, 8, 9]))
    }

    @Test func callLimitAcceptsExactlyOneMiB() async throws {
        #expect(ManagerLaneReplyCap.callLimit == 1_048_576)
        let bytes = CountingBytes(Array(repeating: 0x61, count: 1_048_576))
        let result = try await ManagerLaneReplyCap.collect(bytes, expectedLength: 1_048_576, limit: ManagerLaneReplyCap.callLimit)
        #expect(result == Data(repeating: 0x61, count: 1_048_576))
    }

    @Test func callLimitRejectsAnnouncedOversizeBeforeReading() async {
        let bytes = CountingBytes([0x61])
        await #expect(throws: ManagerLaneReplyCap.TooLarge()) {
            try await ManagerLaneReplyCap.collect(bytes, expectedLength: 1_048_577, limit: ManagerLaneReplyCap.callLimit)
        }
        #expect(bytes.consumed == 0)
    }

    @Test func callLimitRejectsOversizeStream() async {
        let bytes = CountingBytes(Array(repeating: 0x61, count: 1_048_577))
        await #expect(throws: ManagerLaneReplyCap.TooLarge()) {
            try await ManagerLaneReplyCap.collect(bytes, expectedLength: -1, limit: ManagerLaneReplyCap.callLimit)
        }
        #expect(bytes.consumed == 1_048_577)
    }

    @Test func emptyBodyIsAccepted() async throws {
        let result = try await ManagerLaneReplyCap.collect(CountingBytes([]), expectedLength: 0)
        #expect(result == Data())
    }
}
