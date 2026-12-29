// StaticServingTests.swift
//
// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).
//
// The read-plane web dashboard's asset allow-list: exactly the dashboard paths
// resolve to an embedded asset, and anything else, traversal attempts included,
// resolves to nil. No host is started. The tests that serve the dashboard from a
// started host's loopback listener are in the integration target's
// StaticServingTests.swift.

import Foundation
import Testing
@testable import MootManager

// MARK: - Static asset serving

struct StaticServingTests {

    @Test("Asset allow-list maps exactly the dashboard paths and nothing else")
    func allowListIsExact() {
        #expect(StaticAssets.asset(for: "/") != nil)
        #expect(StaticAssets.asset(for: "/index.html") != nil)
        #expect(StaticAssets.asset(for: "/app.css") != nil)
        #expect(StaticAssets.asset(for: "/app.js") != nil)
        #expect(StaticAssets.asset(for: "/semantic-zoom.mjs") == nil)
        // /sigma.js must stay off the list.
        #expect(StaticAssets.asset(for: "/sigma.js") == nil)
        // Anything off the list — including traversal attempts — resolves to nil.
        #expect(StaticAssets.asset(for: "/../StaticAssets.swift") == nil)
        #expect(StaticAssets.asset(for: "/app.css/../app.js") == nil)
        #expect(StaticAssets.asset(for: "/semantic-zoom.mjs.bak") == nil)
        #expect(StaticAssets.asset(for: "/api/server") == nil)
        #expect(StaticAssets.asset(for: "") == nil)
    }

    // A module atlas.list names is served whole at "/" + its entry, query
    // stripped; nothing else under /atlas/ is (the Rust twin is
    // asset_for_serves_only_listed_atlas_modules).
    @Test
    func assetForServesOnlyListedAtlasModules() throws {
        let listed = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Sources/MootManager/DashboardAssets/atlas/atlasSquarify.mjs")
        let asset = try #require(StaticAssets.asset(for: "/atlas/atlasSquarify.mjs?v=2"))
        #expect(asset.body == (try String(contentsOf: listed, encoding: .utf8)))
        #expect(asset.contentType == "text/javascript; charset=utf-8")
        for path in ["/atlas/x.mjs", "/atlas/../app.js", "/semantic-zoom.mjs", "/atlas/", "/atlas.list"] {
            #expect(StaticAssets.asset(for: path) == nil, "\(path)")
        }
    }

    // app.js is the first part app.parts lists, so the served /app.js begins
    // with its bytes (the Rust twin is served_app_js_starts_with_app_js).
    @Test
    func servedAppJSStartsWithAppJS() throws {
        let body = try #require(StaticAssets.asset(for: "/app.js")).body
        let appJS = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Sources/MootManager/DashboardAssets/app.js")
        #expect(body.hasPrefix(try String(contentsOf: appJS, encoding: .utf8)))
    }

    @Test
    func servedAppJSHasLanePanelOnce() throws {
        let body = try #require(StaticAssets.asset(for: "/app.js")).body
        #expect(body.components(separatedBy: "function lanePanel($) {").count - 1 == 1)
    }

    @Test
    func servedAppJSHasLaneConnectionOnce() throws {
        let body = try #require(StaticAssets.asset(for: "/app.js")).body
        #expect(body.components(separatedBy: "function laneConnection($, replyText) {").count - 1 == 1)
    }

    @Test
    func servedAppJSPollsLaneReadWithoutToken() throws {
        let body = try #require(StaticAssets.asset(for: "/app.js")).body
        let start = try #require(body.range(of: "function laneConnection($, replyText) {")?.lowerBound)
        let laneConnection = body[start...]
        #expect(laneConnection.contains("\"/api/lane\""))
        #expect(!laneConnection.contains("Authorization"))
        #expect(!laneConnection.contains("laneToken"))
        #expect(!laneConnection.contains("Bearer"))
        #expect(!laneConnection.contains("/api/control"))
        let headers = laneConnection.components(separatedBy: "headers:")
        #expect(headers.count == 2)
        let object = try #require(headers.dropFirst().first?.split(separator: "{", maxSplits: 1).last?.split(separator: "}", maxSplits: 1).first)
        let names = object.split(separator: ",").map { entry in
            entry.split(separator: ":", maxSplits: 1)[0].trimmingCharacters(in: .whitespacesAndNewlines).trimmingCharacters(in: CharacterSet(charactersIn: "\"'"))
        }
        #expect(names == ["Accept"])
    }

    @Test("Served app includes each review panel exactly once before lane connection")
    func servedAppJSHasReviewPanelsBeforeLaneConnection() throws {
        let body = try #require(StaticAssets.asset(for: "/app.js")).body
        let connection = try #require(body.range(of: "function laneConnection("))
        for name in ["recallPanel", "contradictionsPanel", "reviewListPanel", "factReviewPanel", "proposalReviewPanel"] {
            let declaration = "function \(name)("
            #expect(body.components(separatedBy: declaration).count - 1 == 1, "\(name) must appear exactly once")
            if let range = body.range(of: declaration) {
                #expect(range.lowerBound < connection.lowerBound, "\(name) must precede laneConnection")
            }
        }
    }

    @Test("Served app includes estate setup exactly once before lane connection")
    func servedAppJSHasEstateSetupBeforeLaneConnection() throws {
        let body = try #require(StaticAssets.asset(for: "/app.js")).body
        let declaration = "function estateSetupPanel("
        #expect(body.components(separatedBy: declaration).count - 1 == 1)
        let setup = try #require(body.range(of: declaration))
        let connection = try #require(body.range(of: "function laneConnection("))
        #expect(setup.lowerBound < connection.lowerBound)
    }

    @Test("Served app includes the Review Center view and panel before lane connection")
    func servedAppJSHasReviewCenterBeforeLaneConnection() throws {
        let body = try #require(StaticAssets.asset(for: "/app.js")).body
        let connection = try #require(body.range(of: "function laneConnection("))
        for name in ["reviewCenterView", "reviewCenterPanel"] {
            let declaration = "function \(name)("
            #expect(body.components(separatedBy: declaration).count - 1 == 1)
            let module = try #require(body.range(of: declaration))
            #expect(module.lowerBound < connection.lowerBound)
        }
    }

    @Test("Served app includes the LAN control, Obsidian sync and Transfer views and panels before lane connection")
    func servedAppJSHasLanObsidianTransferBeforeLaneConnection() throws {
        let body = try #require(StaticAssets.asset(for: "/app.js")).body
        let connection = try #require(body.range(of: "function laneConnection("))
        for name in ["lanControlView", "lanControlPanel", "obsidianSyncView", "obsidianSyncPanel", "transferView", "transferPanel"] {
            let declaration = "function \(name)("
            #expect(body.components(separatedBy: declaration).count - 1 == 1)
            let module = try #require(body.range(of: declaration))
            #expect(module.lowerBound < connection.lowerBound)
        }
    }

    @Test("Served app includes service control exactly once before lane connection")
    func servedAppJSHasServiceControlBeforeLaneConnection() throws {
        let body = try #require(StaticAssets.asset(for: "/app.js")).body
        let declaration = "function serviceControlPanel("
        #expect(body.components(separatedBy: declaration).count - 1 == 1)
        let module = try #require(body.range(of: declaration))
        let connection = try #require(body.range(of: "function laneConnection("))
        #expect(module.lowerBound < connection.lowerBound)
    }

    @Test
    func servedAppJSEndsWithLastModule() throws {
        let body = try #require(StaticAssets.asset(for: "/app.js")).body
        #expect(body.hasSuffix("\n}\n"))
    }
}
