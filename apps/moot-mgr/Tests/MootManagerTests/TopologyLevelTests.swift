// TopologyLevelTests.swift
//
// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).

import Foundation
import Testing
@testable import MootManager

// The v4 topology levels as pure functions: stored snapshot bytes in, the
// encoded level payload out. Every expected value is worked out by hand from
// the contract (wings and rooms in snapshot order, label absent when hidden,
// tallies over live edges, bridges by count then ids, room drawers
// representative-first then centrality then id).

/// Two wings (wb hidden, still named "Vault"), three rooms (rb hidden, still
/// named "Closet"), one chest group, six drawers (de and df placed nowhere),
/// one non-drawer node and eight edges (e4 tombstoned).
private let levelSnapshot = #"""
{"structurePending":false,"generatedTs":"2026-07-09T00:00:00Z","communities":[],
 "wings":[{"id":"wa","name":"North","hidden":false,"liveDrawerCount":3},
          {"id":"wb","name":"Vault","hidden":true,"liveDrawerCount":1}],
 "rooms":[{"id":"ra","wingId":"wa","name":"Study","hidden":false,"liveDrawerCount":2},
          {"id":"rb","wingId":"wa","name":"Closet","hidden":true,"liveDrawerCount":1},
          {"id":"rc","wingId":"wb","hidden":true,"liveDrawerCount":1}],
 "chestGroups":[{"id":"ra/0","roomId":"ra","hidden":false,"liveDrawerCount":2}],
 "nodes":[
  {"id":"da","nounType":0,"roomId":"ra","chestGroupId":"ra/0","createdTs":"2026-01-02","lastActiveTs":"2026-01-03",
   "sensitivity":"elevated","udcCode":"5","trust":"verbatim","state":"active","confidence":"high","factCount":1,
   "centrality":0.1,"communityId":2,"representative":false,"x":1},
  {"id":"db","nounType":0,"roomId":"ra","createdTs":"2026-01-01","lastActiveTs":"2026-01-05","tombstonedTs":"2026-01-06",
   "sensitivity":"secret","udcCode":"9","centrality":0.7},
  {"id":"dc","nounType":0,"roomId":"rb"},
  {"id":"dd","nounType":0,"roomId":"rc"},
  {"id":"de","nounType":0,"roomId":"nowhere"},
  {"id":"n1","nounType":1,"roomId":"ra"},
  {"id":"df"}],
 "edges":[
  {"source":"da","target":"db","edgeType":"tunnel","weight":0.5,"decayedWeight":0.5,"createdTs":null,"tombstonedTs":null,
   "kind":"bridge","lifecycle":"active","strength":"strong","contested":false},
  {"source":"db","target":"dc","edgeType":"tunnel","weight":1,"tombstonedTs":null},
  {"source":"dc","target":"dd","edgeType":"kgFact","weight":1},
  {"source":"da","target":"dd","edgeType":"tunnel","weight":1,"tombstonedTs":"2026-01-08"},
  {"source":"da","target":"db","edgeType":"nmf_bond","weight":0.2},
  {"source":"da","target":"n1","edgeType":"kgFact","weight":1},
  {"source":"dd","target":"da","edgeType":"tunnel","weight":1},
  {"source":"db","target":"dd","edgeType":"tunnel","weight":1}]}
"""#

/// Room r names a wing ("ghost") the snapshot does not list; room s is in wing w.
private let unlistedWing = #"""
{"nodes":[{"id":"x","roomId":"r"},{"id":"y","roomId":"s"}],
 "edges":[{"source":"x","target":"y","edgeType":"tunnel"}],
 "wings":[{"id":"w","hidden":false,"liveDrawerCount":1}],
 "rooms":[{"id":"r","wingId":"ghost","name":"Den","hidden":false,"liveDrawerCount":1},
          {"id":"s","wingId":"w","hidden":false,"liveDrawerCount":1}]}
"""#

private let wa = #"{"createdTs":"2026-01-01","drawerCount":3,"hidden":false,"id":"wa","kgFactCount":2,"label":"North","lastActiveTs":"2026-01-05","roomCount":2,"tunnelCount":4}"#
private let wb = #"{"drawerCount":1,"hidden":true,"id":"wb","kgFactCount":1,"roomCount":1,"tunnelCount":2}"#
private let ra = #"{"chestGroupCount":1,"createdTs":"2026-01-01","drawerCount":2,"hidden":false,"id":"ra","kgFactCount":1,"label":"Study","lastActiveTs":"2026-01-05","tunnelCount":4,"wingId":"wa"}"#
private let rb = #"{"chestGroupCount":0,"drawerCount":1,"hidden":true,"id":"rb","kgFactCount":1,"tunnelCount":1,"wingId":"wa"}"#
private let group = #"{"drawerCount":2,"hidden":false,"id":"ra\/0","roomId":"ra"}"#
private let da = #"{"centrality":0.1,"chestGroupId":"ra\/0","communityId":2,"confidence":"high","createdTs":"2026-01-02","factCount":1,"id":"da","lastActiveTs":"2026-01-03","representative":false,"roomId":"ra","sensitivity":"elevated","state":"active","trust":"verbatim","udcCode":"5"}"#
private let db = #"{"centrality":0.7,"communityId":0,"createdTs":"2026-01-01","factCount":0,"id":"db","lastActiveTs":"2026-01-05","representative":false,"roomId":"ra","sensitivity":"secret","tombstonedTs":"2026-01-06"}"#
private let e1 = #"{"contested":false,"edgeType":"tunnel","kind":"bridge","lifecycle":"active","source":"da","strength":"strong","target":"db","weight":0.5}"#
private let e5 = #"{"edgeType":"nmf_bond","source":"da","target":"db","weight":0.2}"#
private let wingBridges = #"[{"edgeCount":2,"edgeType":"tunnel","source":"wa","target":"wb"},{"edgeCount":1,"edgeType":"kgFact","source":"wa","target":"wb"}]"#
private let roomBridge = #"{"edgeCount":1,"edgeType":"tunnel","source":"ra","target":"rb"}"#

/// The envelope in sorted-key order with the given arrays.
private func envelope(level: String, focus: String? = nil, pending: Bool = false, generatedTs: String? = "2026-07-09T00:00:00Z",
                      total: Int = 6, truncated: Bool = false, wings: String = "[]", rooms: String = "[]",
                      groups: String = "[]", drawers: String = "[]", edges: String = "[]",
                      wingBridges: String = "[]", roomBridges: String = "[]") -> String {
    #"{"chestGroups":\#(groups),"drawers":\#(drawers),"edges":\#(edges),"estate":"all","#
        + (focus.map { #""focus":"\#($0)","# } ?? "")
        + (generatedTs.map { #""generatedTs":"\#($0)","# } ?? "")
        + #""level":"\#(level)","roomBridges":\#(roomBridges),"rooms":\#(rooms),"structurePending":\#(pending),"#
        + #""totalDrawerCount":\#(total),"truncated":\#(truncated),"wingBridges":\#(wingBridges),"wings":\#(wings),"#
        + #""wireShape":"topology-v4"}"#
}

@Suite struct TopologyLevelTests {
    struct ParseRow: Sendable, CustomTestStringConvertible {
        let level: String?
        let focus: String?
        let expected: Result<TopologyLevel?, TopologyLevel.Refusal>
        var testDescription: String { "level=\(level ?? "-") focus=\(focus ?? "-")" }
    }

    @Test(arguments: [
        ParseRow(level: nil, focus: nil, expected: .success(nil)),
        ParseRow(level: "full", focus: "x", expected: .success(nil)),
        ParseRow(level: "wings", focus: nil, expected: .success(.wings)),
        ParseRow(level: "wings", focus: "wa", expected: .success(.wings)),
        ParseRow(level: "wing", focus: "wa", expected: .success(.wing(focus: "wa"))),
        ParseRow(level: "room", focus: "ra", expected: .success(.room(focus: "ra"))),
        ParseRow(level: "wing", focus: nil, expected: .failure(.focusRequired)),
        ParseRow(level: "room", focus: "", expected: .failure(.focusRequired)),
        ParseRow(level: "estate", focus: "x", expected: .failure(.unknownLevel)),
        ParseRow(level: "community", focus: "x", expected: .failure(.unknownLevel)),
        ParseRow(level: "local", focus: "x", expected: .failure(.unknownLevel)),
        ParseRow(level: "bogus", focus: nil, expected: .failure(.unknownLevel)),
        ParseRow(level: "", focus: nil, expected: .failure(.unknownLevel)),
    ])
    func parse(row: ParseRow) {
        #expect(Result { () throws(TopologyLevel.Refusal) in try TopologyLevel.parse(level: row.level, focus: row.focus) } == row.expected)
    }

    struct PayloadRow: Sendable, CustomTestStringConvertible {
        let name: String
        var snapshot = levelSnapshot
        let level: TopologyLevel
        var bridgeLimit = 2_000
        var drawerLimit = 2_000
        var edgeLimit = 12_000
        let json: String
        var testDescription: String { name }
    }

    @Test(arguments: [
        PayloadRow(name: "wings: every wing, hidden wing unlabelled, every wing bridge", level: .wings,
                   json: envelope(level: "wings", wings: "[\(wa),\(wb)]", wingBridges: wingBridges)),
        PayloadRow(name: "wing: its rooms, hidden room unlabelled, bridges among them", level: .wing(focus: "wa"),
                   json: envelope(level: "wing", focus: "wa", wings: "[\(wa)]", rooms: "[\(ra),\(rb)]",
                                  roomBridges: "[\(roomBridge)]")),
        PayloadRow(name: "wing: bridges past the budget are cut", level: .wing(focus: "wa"), bridgeLimit: 0,
                   json: envelope(level: "wing", focus: "wa", truncated: true, wings: "[\(wa)]", rooms: "[\(ra),\(rb)]")),
        PayloadRow(name: "room: centrality orders drawers, live edges between them", level: .room(focus: "ra"),
                   json: envelope(level: "room", focus: "ra", wings: "[\(wa)]", rooms: "[\(ra)]", groups: "[\(group)]",
                                  drawers: "[\(db),\(da)]", edges: "[\(e1),\(e5)]")),
        PayloadRow(name: "room: drawers past the budget are cut with their edges", level: .room(focus: "ra"), drawerLimit: 1,
                   json: envelope(level: "room", focus: "ra", truncated: true, wings: "[\(wa)]", rooms: "[\(ra)]",
                                  groups: "[\(group)]", drawers: "[\(db)]")),
        PayloadRow(name: "room: edges past the budget keep the structural one", level: .room(focus: "ra"), edgeLimit: 1,
                   json: envelope(level: "room", focus: "ra", truncated: true, wings: "[\(wa)]", rooms: "[\(ra)]",
                                  groups: "[\(group)]", drawers: "[\(db),\(da)]", edges: "[\(e1)]")),
        PayloadRow(name: "wing: unknown focus is empty, not pending", level: .wing(focus: "zz"),
                   json: envelope(level: "wing", focus: "zz")),
        PayloadRow(name: "room: unknown focus is empty, not pending", level: .room(focus: "zz"),
                   json: envelope(level: "room", focus: "zz")),
        PayloadRow(name: "bytes that do not decode are pending", snapshot: "not json", level: .room(focus: "ra"),
                   json: envelope(level: "room", focus: "ra", pending: true, generatedTs: nil, total: 0)),
        PayloadRow(name: "a pending snapshot is pending", snapshot: #"{"structurePending":true,"nodes":[{"id":"x"}],"edges":[]}"#,
                   level: .wings, json: envelope(level: "wings", pending: true, generatedTs: nil, total: 0)),
        PayloadRow(name: "a snapshot without containers places nothing",
                   snapshot: #"{"nodes":[{"id":"x","roomId":"r"},{"id":"y","nounType":2}],"edges":[]}"#, level: .wings,
                   json: envelope(level: "wings", generatedTs: nil, total: 1)),
        PayloadRow(name: "an unhidden wing without a name has no label",
                   snapshot: #"{"nodes":[],"edges":[],"wings":[{"id":"w","hidden":false,"liveDrawerCount":0}]}"#, level: .wings,
                   json: envelope(level: "wings", generatedTs: nil, total: 0,
                                  wings: #"[{"drawerCount":0,"hidden":false,"id":"w","kgFactCount":0,"roomCount":0,"tunnelCount":0}]"#)),
        PayloadRow(name: "a wing missing hidden is hidden and has no label",
                   snapshot: #"{"nodes":[],"edges":[],"wings":[{"id":"w","name":"Hush"}]}"#, level: .wings,
                   json: envelope(level: "wings", generatedTs: nil, total: 0,
                                  wings: #"[{"drawerCount":0,"hidden":true,"id":"w","kgFactCount":0,"roomCount":0,"tunnelCount":0}]"#)),
        PayloadRow(name: "a room missing hidden and wingId has no label, no wingId and no wing",
                   snapshot: #"{"nodes":[],"edges":[],"wings":[{"id":"w","hidden":false}],"rooms":[{"id":"t","name":"Nook"}]}"#,
                   level: .room(focus: "t"),
                   json: envelope(level: "room", focus: "t", generatedTs: nil, total: 0,
                                  rooms: #"[{"chestGroupCount":0,"drawerCount":0,"hidden":true,"id":"t","kgFactCount":0,"tunnelCount":0}]"#)),
        PayloadRow(name: "wings: a room of an unlisted wing adds no wing tally and no wing bridge",
                   snapshot: unlistedWing, level: .wings,
                   json: envelope(level: "wings", generatedTs: nil, total: 2,
                                  wings: #"[{"drawerCount":1,"hidden":false,"id":"w","kgFactCount":0,"roomCount":1,"tunnelCount":1}]"#)),
        PayloadRow(name: "room: a room of an unlisted wing still serves its drawers", snapshot: unlistedWing,
                   level: .room(focus: "r"),
                   json: envelope(level: "room", focus: "r", generatedTs: nil, total: 2,
                                  rooms: #"[{"chestGroupCount":0,"drawerCount":1,"hidden":false,"id":"r","kgFactCount":0,"label":"Den","tunnelCount":1,"wingId":"ghost"}]"#,
                                  drawers: #"[{"centrality":0,"communityId":0,"factCount":0,"id":"x","representative":false,"roomId":"r"}]"#)),
    ])
    func payload(row: PayloadRow) throws {
        let level = row.level.payload(snapshot: TopologyLevelSnapshot.read(Data(row.snapshot.utf8)), estate: "all",
                                      bridgeLimit: row.bridgeLimit, drawerLimit: row.drawerLimit, edgeLimit: row.edgeLimit)
        let json = String(decoding: try APIJSON.encode(level), as: UTF8.self)
        #expect(json == row.json)
        #expect(!json.contains("Vault") && !json.contains("Closet") && !json.contains("Hush") && !json.contains("Nook"))
    }

    struct EdgeCapRow: Sendable, CustomTestStringConvertible {
        var name = "chain with overlays"
        /// Drawers a (representative), b, c, d. By default: a-b and b-c tunnels,
        /// c-d kgFact, then twenty nmf_bond overlays alternating a-d and b-c.
        var edges = [
            #"{"source":"a","target":"b","edgeType":"tunnel","weight":1}"#,
            #"{"source":"b","target":"c","edgeType":"tunnel","weight":0.8}"#,
            #"{"source":"c","target":"d","edgeType":"kgFact","weight":0.3}"#,
        ] + (0..<20).map { $0.isMultiple(of: 2)
            ? #"{"source":"a","target":"d","edgeType":"nmf_bond","weight":0.2}"#
            : #"{"source":"b","target":"c","edgeType":"nmf_bond","weight":0.2}"# }
        let limit: Int
        let kept: [String]
        var testDescription: String { "\(name), limit \(limit)" }
    }

    @Test(arguments: [
        EdgeCapRow(limit: 3, kept: ["a-b:tunnel", "b-c:tunnel", "c-d:kgFact"]),
        EdgeCapRow(limit: 4, kept: ["a-b:tunnel", "b-c:tunnel", "c-d:kgFact", "a-d:nmf_bond"]),
        EdgeCapRow(limit: 0, kept: []),
        EdgeCapRow(limit: 23, kept: ["a-b:tunnel", "b-c:tunnel", "c-d:kgFact"]
                   + Array(repeating: ["a-d:nmf_bond", "b-c:nmf_bond"], count: 10).flatMap { $0 }),
        EdgeCapRow(name: "triangle: the forest edge c-d beats the stronger cycle edge b-c",
                   edges: [#"{"source":"a","target":"b","edgeType":"tunnel","weight":1}"#,
                           #"{"source":"a","target":"c","edgeType":"tunnel","weight":0.8}"#,
                           #"{"source":"b","target":"c","edgeType":"tunnel","weight":0.9}"#,
                           #"{"source":"c","target":"d","edgeType":"kgFact","weight":0.3}"#],
                   limit: 3, kept: ["a-b:tunnel", "a-c:tunnel", "c-d:kgFact"]),
    ])
    func edgeCap(row: EdgeCapRow) throws {
        let drawers = try JSONDecoder().decode([TopologyLevelNodeDecode].self, from: Data(#"""
            [{"id":"a","centrality":1,"representative":true},{"id":"b","centrality":0.5},
             {"id":"c","centrality":0.5},{"id":"d","centrality":0.5}]
            """#.utf8))
        let edges = try JSONDecoder().decode([TopologyLevelEdgeDecode].self,
                                             from: Data(("[" + row.edges.joined(separator: ",") + "]").utf8))
        let bounded = TopologyEdgeCap.bounded(edges, drawers: drawers, limit: row.limit)
        #expect(bounded.map { "\($0.source)-\($0.target):\($0.edgeType)" } == row.kept)
    }
}
