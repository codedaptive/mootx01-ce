// EstateHLCClockTests fixtures shared by the split files of the suite declared in EstateHLCClockTests.swift.
// Past 150 lines: the setup for EstateHLCClockTests's tests; one file keeps the helpers its tests share.

import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import CorpusKit

extension EstateHLCClockTests {
    /// The instant the fixture rows are written with. `created_at` takes it, and no
    /// stamp in these tests depends on it.
    static let clockRowsNow = Date(timeIntervalSince1970: 1_700_000_000)

    /// Ingest past a seed of `rows` and return the first stamp the probe gets.
    func stampAfterSeeding(_ rows: [HLC]) async throws -> HLC? {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.migrate(to: BundleStore.schemaDeclaration)
        let store = BundleStore(storage: storage)
        try await store.insert(rows.enumerated().map { index, hlc in
            Chunk(sourceID: "row-\(index)", startOffset: 0, length: 6, text: "Row \(index).", hlc: hlc)
        }, now: Self.clockRowsNow)
        let corpus = try await Corpus(storage: storage)
        try await corpus.ingest("Sanitised seed probe.", sourceID: "probe", now: Date(timeIntervalSince1970: 1))
        return try await store.chunksForSource("probe").first?.hlc
    }

    struct ClockVectorKey: CodingKey {
        let stringValue: String
        var intValue: Int? { nil }
        init(_ value: String) { stringValue = value }
        init?(stringValue: String) { self.init(stringValue) }
        init?(intValue: Int) { return nil }
    }

    static func vectorContainer(_ decoder: any Decoder, keys: Set<String>) throws -> KeyedDecodingContainer<ClockVectorKey> {
        let container = try decoder.container(keyedBy: ClockVectorKey.self)
        guard Set(container.allKeys.map(\.stringValue)).isSubset(of: keys) else {
            throw DecodingError.dataCorrupted(.init(codingPath: decoder.codingPath, debugDescription: "Unknown clock vector key"))
        }
        return container
    }

    static func requireVector(_ valid: Bool, _ decoder: any Decoder, _ message: String) throws {
        guard valid else {
            throw DecodingError.dataCorrupted(.init(codingPath: decoder.codingPath, debugDescription: message))
        }
    }

    /// The shared chunk clock vectors, `chunk_clock_vectors_v2`. Every key is checked
    /// against its allowed set, so a misspelled key or an out-of-domain value fails the
    /// decode rather than being ignored.
    struct ClockVectors: Decodable {
        /// A seed is a stored `(physical_time, logical_count)` pair that the seed rule may
        /// pick. It is used exactly as stored, so the logical count keeps the whole Int32
        /// range. Only a negative value is outside the domain.
        struct Seed: Decodable {
            let physical: Int64
            let logical: Int32
            init(from decoder: any Decoder) throws {
                let c = try vectorContainer(decoder, keys: ["physical", "logical"])
                physical = try c.decode(Int64.self, forKey: .init("physical"))
                logical = try c.decode(Int32.self, forKey: .init("logical"))
                try requireVector(physical >= 0 && logical >= 0, decoder, "Seed is outside the stored clock domain")
            }
        }
        struct Repeated: Decodable {
            let now: Int64
            let count: Int
            init(from decoder: any Decoder) throws {
                let c = try vectorContainer(decoder, keys: ["now", "count"])
                now = try c.decode(Int64.self, forKey: .init("now"))
                count = try c.decode(Int.self, forKey: .init("count"))
                try requireVector(count > 0, decoder, "Repeat must send at least one stamp")
            }
        }
        struct Case: Decodable {
            let name: String
            let seed: Seed?
            let empty_calls: [Int64]?
            let sends: [Int64]?
            let expected: [[Int64]]?
            /// Only `counter_exhausted`: the first send raises `CorpusKitError.counterExhausted`.
            let expected_refusal: String?
            let send_repeat: Repeated?
            let expected_tail: [[Int64]]?
            let all_packed_distinct: Bool?

            init(from decoder: any Decoder) throws {
                let c = try vectorContainer(decoder, keys: ["name", "seed", "empty_calls", "sends", "expected", "expected_refusal", "send_repeat", "expected_tail", "all_packed_distinct"])
                name = try c.decode(String.self, forKey: .init("name"))
                seed = try c.decodeIfPresent(Seed.self, forKey: .init("seed"))
                empty_calls = c.contains(.init("empty_calls")) ? try c.decode([Int64].self, forKey: .init("empty_calls")) : nil
                sends = c.contains(.init("sends")) ? try c.decode([Int64].self, forKey: .init("sends")) : nil
                expected = c.contains(.init("expected")) ? try c.decode([[Int64]].self, forKey: .init("expected")) : nil
                expected_refusal = try c.decodeIfPresent(String.self, forKey: .init("expected_refusal"))
                send_repeat = c.contains(.init("send_repeat")) ? try c.decode(Repeated.self, forKey: .init("send_repeat")) : nil
                expected_tail = c.contains(.init("expected_tail")) ? try c.decode([[Int64]].self, forKey: .init("expected_tail")) : nil
                all_packed_distinct = c.contains(.init("all_packed_distinct")) ? try c.decode(Bool.self, forKey: .init("all_packed_distinct")) : nil
                try requireVector(!name.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty, decoder, "Case needs a name")
                // Input modes are exclusive: neither port may ignore or append an
                // explicit sends list when the same case supplies send_repeat.
                try requireVector((sends != nil) != (send_repeat != nil), decoder, "Case needs exactly one send input")
                let count = sends?.count ?? send_repeat?.count ?? 0
                try requireVector(count > 0, decoder, "Case needs nonempty sends")
                try requireVector(expected != nil || expected_tail != nil, decoder, "Case needs an expected sequence or tail")
                if let refusal = expected_refusal {
                    // A refused case takes an explicit sends list. Its first send raises
                    // the refusal, the clock commits nothing, and it expects no stamps.
                    try requireVector(refusal == "counter_exhausted", decoder, "Unknown refusal")
                    try requireVector(sends != nil, decoder, "A refused case takes an explicit sends list")
                    try requireVector(expected?.isEmpty == true && expected_tail == nil, decoder, "A refused case expects an empty sequence and no tail")
                } else if let expected {
                    try requireVector(expected.count == count, decoder, "Expected sequence must cover every send")
                }
                if let tail = expected_tail {
                    try requireVector(!tail.isEmpty && tail.count <= count, decoder, "Expected tail must be nonempty and bounded by sends")
                }
                for triple in (expected ?? []) + (expected_tail ?? []) {
                    try requireVector(triple.count == 3, decoder, "Expected stamp must be a triple")
                    try requireVector(triple[0] >= 0 && (0...65535).contains(triple[1]) && triple[2] == 1, decoder, "Expected stamp is outside the clock domain")
                }
            }
        }
        /// One seed-selection vector: decoded stored rows and the seed the selection
        /// rule must pick from them (nil for an empty estate). Rows may sit outside the
        /// clock domain on purpose: sanitising them is the rule.
        struct SeedSelection: Decodable {
            let name: String
            let rows: [(physical: Int64, logical: Int32)]
            let expected: (physical: Int64, logical: Int32)?

            init(from decoder: any Decoder) throws {
                let c = try vectorContainer(decoder, keys: ["name", "rows", "expected"])
                name = try c.decode(String.self, forKey: .init("name"))
                try requireVector(!name.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty, decoder, "Seed selection needs a name")
                let rawRows = try c.decode([[Int64]].self, forKey: .init("rows"))
                try requireVector(rawRows.allSatisfy { $0.count == 2 && Int32(exactly: $0[1]) != nil }, decoder, "Seed selection row must be a [physical, logical] pair")
                rows = rawRows.map { (physical: $0[0], logical: Int32($0[1])) }
                // The key is required even when its value is null, so a misspelled
                // or forgotten expectation cannot read as "expects an empty estate".
                try requireVector(c.contains(.init("expected")), decoder, "Seed selection needs an expected seed or null")
                if let pair = try c.decodeIfPresent([Int64].self, forKey: .init("expected")) {
                    try requireVector(pair.count == 2 && pair[0] >= 0 && pair[1] >= 0 && pair[1] <= Int64(Int32.max), decoder, "Expected seed is outside the stored clock domain")
                    expected = (physical: pair[0], logical: Int32(pair[1]))
                } else {
                    expected = nil
                }
            }
        }

        let cases: [Case]
        let seed_selection: [SeedSelection]

        init(from decoder: any Decoder) throws {
            let c = try vectorContainer(decoder, keys: ["schema", "description", "node_id", "max_logical", "cases", "seed_selection"])
            let schema = try c.decode(String.self, forKey: .init("schema"))
            _ = try c.decode(String.self, forKey: .init("description"))
            let node = try c.decode(Int64.self, forKey: .init("node_id"))
            let logical = try c.decode(Int64.self, forKey: .init("max_logical"))
            try requireVector(schema == "chunk_clock_vectors_v2" && node == 1 && logical == 65535, decoder, "Unsupported clock vector metadata")
            cases = try c.decode([Case].self, forKey: .init("cases"))
            try requireVector(!cases.isEmpty, decoder, "Clock vectors need at least one case")
            seed_selection = try c.decode([SeedSelection].self, forKey: .init("seed_selection"))
            try requireVector(!seed_selection.isEmpty, decoder, "Clock vectors need at least one seed selection")
        }

        static func load() throws -> Self {
            let url = try #require(Bundle.module.url(forResource: "chunk_clock_vectors", withExtension: "json", subdirectory: "SharedVectors"))
            return try decode(Data(contentsOf: url))
        }

        static func decode(_ data: Data) throws -> Self {
            try JSONDecoder().decode(Self.self, from: data)
        }
    }

    /// Asserts that one stamp request raises `CorpusKitError.counterExhausted`.
    func expectCounterExhausted(_ clock: EstateHLCClock, now: Int64, label: String) {
        do {
            let stamps = try clock.chunkStamps(count: 1, now: now)
            Issue.record("\(label): a refused send returned \(stamps)")
        } catch {
            #expect((error as? CorpusKitError) == CorpusKitError.counterExhausted, "\(label): \(error)")
        }
    }
}
