import Foundation
import Testing
import CorpusKit
import LocusKit
@testable import GeniusLocusKit

@Suite struct EncodeFactHalvesTests {
    enum Reply: Sendable {
        case vectors(Int)
        case fail(EncoderError)
    }

    enum Gate: Sendable {
        case absent, busy, enterOnCall(Int)
    }

    struct Row: Sendable {
        let name: String
        let count: Int
        let gate: Gate
        let replies: [Reply]
        let expected: [String]
        let calls: Int
        let gaveWay: Bool
    }

    actor Encoder: SpanEncoder {
        nonisolated let spec: EncoderModelSpec = .floor
        let gate: ForegroundGate
        let enterOnCall: Int
        var replies: [Reply]
        private(set) var calls = 0

        init(gate: ForegroundGate, enterOnCall: Int, replies: [Reply]) {
            self.gate = gate
            self.enterOnCall = enterOnCall
            self.replies = replies
        }

        func encodeQuery(_ text: String) async throws -> [Float] { [1, 0] }

        func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
            calls += 1
            if calls == enterOnCall { gate.enter() }
            guard !replies.isEmpty else { throw EncoderError.inferenceFailed("unexpected call") }
            switch replies.removeFirst() {
            case .vectors(let count): return Array(repeating: [1, 0], count: count)
            case .fail(let error): throw error
            }
        }
    }

    static let rows: [Row] = [
        .init(name: "no facts makes no call", count: 0, gate: .absent, replies: [], expected: [], calls: 0, gaveWay: false),
        .init(name: "one batch call carries every half", count: 2, gate: .absent, replies: [.vectors(4)], expected: ["ok", "ok"], calls: 1, gaveWay: false),
        .init(name: "a wrong batch count encodes per fact", count: 2, gate: .absent, replies: [.vectors(3), .vectors(2), .vectors(2)], expected: ["ok", "ok"], calls: 3, gaveWay: false),
        .init(name: "a lane-fatal batch leaves every fact owed", count: 2, gate: .absent, replies: [.fail(.modelDead("off"))], expected: [], calls: 1, gaveWay: false),
        .init(name: "a per-fact lane-fatal error ends the list", count: 3, gate: .absent, replies: [.fail(.inferenceFailed("bad")), .vectors(2), .fail(.deadlineExceeded("run"))], expected: ["ok"], calls: 3, gaveWay: false),
        .init(name: "a per-fact wrong count or error is that fact's failure", count: 3, gate: .absent, replies: [.fail(.inferenceFailed("bad")), .vectors(1), .fail(.inferenceFailed("bad")), .vectors(2)], expected: ["err", "err", "ok"], calls: 4, gaveWay: false),
        .init(name: "no facts under a busy gate makes no call and does not give way", count: 0, gate: .busy, replies: [], expected: [], calls: 0, gaveWay: false),
        .init(name: "a busy gate before the batch makes no call and gives way", count: 2, gate: .busy, replies: [], expected: [], calls: 0, gaveWay: true),
        .init(name: "a gate busy after the batch call gives way before fact 0", count: 2, gate: .enterOnCall(1), replies: [.vectors(3)], expected: [], calls: 1, gaveWay: true),
        .init(name: "a gate busy during fact 7 gives way before fact 8", count: 10, gate: .enterOnCall(9), replies: [.vectors(3)] + Array(repeating: .vectors(2), count: 8), expected: Array(repeating: "ok", count: 8), calls: 9, gaveWay: true),
    ]

    @Test(arguments: rows)
    func encodeFactHalvesRows(_ row: Row) async {
        let gate = ForegroundGate()
        let given: ForegroundGate?
        let enterOnCall: Int
        switch row.gate {
        case .absent: given = nil; enterOnCall = 0
        case .busy: given = gate; enterOnCall = 0; gate.enter()
        case .enterOnCall(let call): given = gate; enterOnCall = call
        }
        defer { if gate.isBusy { gate.leave() } }
        let encoder = Encoder(gate: gate, enterOnCall: enterOnCall, replies: row.replies)
        let facts = (0..<row.count).map {
            KGFact(id: "fact-\($0)", subject: "Ada", predicate: "lives_in", object: "Paris",
                   sourceDrawerID: "source", filedAt: Date(timeIntervalSince1970: 0))
        }
        let result = await GeniusLocusKit().encodeFactHalves(facts, encoder: encoder, gate: given)
        let shape = result.halves.map { half in
            switch half {
            case .success(let vectors): vectors.count == 2 ? "ok" : "wrong"
            case .failure: "err"
            }
        }
        #expect(shape == row.expected, "\(row.name)")
        #expect(await encoder.calls == row.calls, "\(row.name)")
        #expect(result.gaveWay == row.gaveWay, "\(row.name)")
    }
}
