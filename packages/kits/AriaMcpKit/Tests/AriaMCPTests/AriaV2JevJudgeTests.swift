// AriaV2JevJudgeTests.swift
//
// The two Jev judge setting tools through the live v2 dispatcher.
// `moot_jev_judge_status` takes no argument and shows the switch, its origin
// and whether a key is set, never the key; a frozen serve answers it.
// `moot_jev_judge_set` can only turn the judge off and clear the key:
// `judge: on` and any key argument are refused, the key never echoed,
// and no tool in the catalog takes a key-shaped argument. A frozen serve
// refuses the set tool.

import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

@Suite("ARIA v2 Jev judge tools", .serialized)
struct AriaV2JevJudgeTests {

    /// A made-up key shape; no real key appears in any test.
    private let fixtureKey = "fixture-key-0001"

    private func makeDispatcher(frozen: Bool = false, storage existing: InMemoryStorage? = nil)
        async throws -> (ToolDispatcher, InMemoryStorage) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-jev-judge")
        let storage = existing ?? InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        if existing == nil { _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant) }
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return (ToolDispatcher(kit: kit, handle: handle, posture: frozen ? .frozen : .live), storage)
    }

    private func data(_ result: JSONValue) -> JSONValue? {
        result.objectValue?["structuredContent"]?.objectValue?["data"]
    }

    private func errorCode(_ result: JSONValue) -> JSONValue? {
        result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"]
    }

    private func state(_ judge: String, _ origin: String, _ keySet: Bool) -> JSONValue {
        .object(["judge": .string(judge), "origin": .string(origin), "key_set": .bool(keySet)])
    }

    /// The whole response as text, to prove the key is nowhere in it.
    private func rendered(_ value: JSONValue) throws -> String {
        String(decoding: try value.encoded(), as: UTF8.self)
    }

    /// Seed the rows the CLI writes (the judge on, a key set) straight into
    /// the table, as `mootx01 jev-judge on --key-stdin` would.
    private func seedOnWithKey(_ storage: InMemoryStorage) async throws {
        _ = try await EstatePreferenceTable(storage: storage)
            .setJevJudge(judge: "on", key: fixtureKey, clearKey: false, allowPlaintextKey: true, now: Date(timeIntervalSince1970: 1_790_000_000))
    }

    @Test("status shows off by default; MCP turns the judge off and clears the key, never showing it")
    func statusOffAndClear() async throws {
        let (live, storage) = try await makeDispatcher()
        let shown = try await live.dispatch(name: "moot_jev_judge_status", arguments: .object([:]))
        #expect(data(shown) == state("off", "default", false))

        try await seedOnWithKey(storage)
        let now = try await live.dispatch(name: "moot_jev_judge_status", arguments: .object([:]))
        #expect(data(now) == state("on", "setting", true))
        #expect(!(try rendered(now)).contains(fixtureKey))

        let off = try await live.dispatch(name: "moot_jev_judge_set", arguments: .object(["judge": .string("off")]))
        #expect(data(off) == .object(["origin": .string("setting"), "key_set": .bool(true)]))
        #expect(!(try rendered(off)).contains(fixtureKey))
        let table = EstatePreferenceTable(storage: storage)
        #expect(try await table.value(.jevJudgeSwitch) == "off")

        let cleared = try await live.dispatch(name: "moot_jev_judge_set", arguments: .object(["clear_key": .bool(true)]))
        #expect(data(cleared) == .object(["judge": .string("off"), "origin": .string("setting")]))
        #expect(try await table.value(.jevJudgeKey) == nil)
    }

    @Test("MCP cannot set a key or turn the judge on; the key is never echoed and the rows are unchanged")
    func cannotSetKeyOrTurnOn() async throws {
        let (live, storage) = try await makeDispatcher()
        let cases: [(JSONValue, String, String)] = [
            (.object(["judge": .string("on")]), "$.judge", "turning the Jev judge on is CLI-only"),
            (.object(["key": .string(fixtureKey)]), "$.key", "Unknown argument 'key'."),
            (.object(["judge": .string("off"), "key": .string(fixtureKey)]), "$.key", "Unknown argument 'key'."),
        ]
        for (arguments, path, message) in cases {
            do {
                _ = try await live.dispatch(name: "moot_jev_judge_set", arguments: arguments)
                Issue.record("\(path) must be refused")
            } catch let error as JSONRPCError {
                #expect(error.code == JSONRPCErrorCode.invalidParams)
                #expect(error.data?.objectValue?["path"] == .string(path))
                #expect(error.message == message)
                #expect(!(try rendered(error.data ?? .null)).contains(fixtureKey))
                #expect(!error.message.contains(fixtureKey))
            }
        }
        #expect(try await EstatePreferenceTable(storage: storage).values().isEmpty)
    }

    @Test("bad arguments are invalid arguments")
    func invalidArguments() async throws {
        let (live, storage) = try await makeDispatcher()
        let cases: [(JSONValue, String)] = [
            (.object(["judge": .string("maybe")]), "$.judge"),
            (.object(["clear_key": .bool(false)]), "$"),
            (.object([:]), "$"),
        ]
        for (arguments, path) in cases {
            do {
                _ = try await live.dispatch(name: "moot_jev_judge_set", arguments: arguments)
                Issue.record("\(arguments) must be refused")
            } catch let error as JSONRPCError {
                #expect(error.code == JSONRPCErrorCode.invalidParams)
                #expect(error.data?.objectValue?["path"] == .string(path))
            }
        }
        do {
            _ = try await live.dispatch(name: "moot_jev_judge_status", arguments: .object(["judge": .string("on")]))
            Issue.record("a status argument must be refused")
        } catch let error as JSONRPCError {
            #expect(error.message == "moot_jev_judge_status is inspection-only in ARIA v2 and accepts no arguments")
        }
        #expect(try await EstatePreferenceTable(storage: storage).values().isEmpty)
    }

    @Test("a frozen serve answers the status tool and refuses the set tool, the rows unchanged")
    func frozenServe() async throws {
        let (_, storage) = try await makeDispatcher()
        let (frozen, _) = try await makeDispatcher(frozen: true, storage: storage)
        let shown = try await frozen.dispatch(name: "moot_jev_judge_status", arguments: .object([:]))
        #expect(data(shown) == state("off", "default", false))
        let refused = try await frozen.dispatch(name: "moot_jev_judge_set", arguments: .object(["judge": .string("off")]))
        #expect(errorCode(refused) == .string("estate_frozen"))
        #expect(try await EstatePreferenceTable(storage: storage).values().isEmpty)
    }

    /// Whether `name` is a key-shaped argument name: one a credential would
    /// travel in.
    static func isKeyShaped(_ name: String) -> Bool {
        let lower = name.lowercased()
        let exact: Set<String> = ["key", "api_key", "apikey", "secret", "token", "password", "credential",
                                  "access_token", "auth_token"]
        return exact.contains(lower) || ["_key", "_token", "_secret", "_password"].contains { lower.hasSuffix($0) }
    }

    /// Whether a property schema can carry a string: typed `string`, a type
    /// list naming `string`, or untyped (an `enum`, `oneOf` or bare schema).
    static func mayHoldString(_ property: JSONValue) -> Bool {
        switch property.objectValue?["type"] {
        case nil: return true
        case .string(let type)?: return type == "string"
        case .array(let types)?: return types.contains(.string("string"))
        default: return false
        }
    }

    /// Every property of `schema`, searched recursively, that may hold a
    /// string and whose name is key-shaped, as `path.name`.
    static func keyShapedStringProperties(_ schema: JSONValue, path: String) -> [String] {
        guard case .object(let object) = schema else {
            if case .array(let items) = schema {
                return items.flatMap { keyShapedStringProperties($0, path: path) }
            }
            return []
        }
        var found: [String] = []
        if case .object(let properties)? = object["properties"] {
            for (name, property) in properties
                where isKeyShaped(name) && mayHoldString(property) {
                found.append("\(path).\(name)")
            }
        }
        for (member, value) in object { found += keyShapedStringProperties(value, path: "\(path)/\(member)") }
        return found
    }

    @Test("no tool in the catalog takes a key-shaped argument")
    func noToolTakesAKey() {
        #expect(Self.isKeyShaped("key") && Self.isKeyShaped("api_key") && Self.isKeyShaped("auth_token"))
        #expect(!Self.isKeyShaped("clear_key_set") && !Self.isKeyShaped("keystones"))
        // Red check: a key-taking input is caught by the walk.
        let removed: JSONValue = .object(["type": .string("object"),
            "properties": .object(["key": .object(["type": .string("string")]), "clear_key": .object(["type": .string("boolean")])])])
        #expect(Self.keyShapedStringProperties(removed, path: "moot_jev_judge_set") == ["moot_jev_judge_set.key"])
        #expect(Self.mayHoldString(.object(["type": .array([.string("string"), .string("null")])])))
        #expect(Self.mayHoldString(.object(["enum": .array([.string("x")])])))
        #expect(!Self.mayHoldString(.object(["type": .string("boolean")])))
        #expect(AriaV2SelectedCatalog.descriptors.count >= 89)
        let found = AriaV2SelectedCatalog.descriptors.flatMap {
            Self.keyShapedStringProperties($0.inputSchema, path: $0.publicName)
        }
        // Named arguments that are not credentials: composed recall's
        // `sequence.key` is the ordering key ("event_time" or a chain position).
        // Each must still be found, so an exemption never outlives its argument.
        let notCredentials: Set<String> = ["moot_recall_composed/properties/sequence.key"]
        #expect(notCredentials.isSubset(of: Set(found)), "a stale exemption: \(notCredentials.subtracting(found))")
        let credentials = found.filter { !notCredentials.contains($0) }
        #expect(credentials.isEmpty, "key-shaped tool arguments: \(credentials)")
    }
}
