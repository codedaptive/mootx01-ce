// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).
import Foundation
import Testing
@testable import MootManager

@Suite struct LaneTransferIntegrationTests {
    private let routes = [("POST", "/api/lane/transfer/import-source"), ("POST", "/api/lane/transfer/import-plan"), ("POST", "/api/lane/transfer/import-execute"), ("POST", "/api/lane/transfer/export-destination"), ("GET", "/api/lane/transfer/export-scopes"), ("POST", "/api/lane/transfer/export-plan"), ("POST", "/api/lane/transfer/export-execute"), ("GET", "/api/lane/transfer/job?jobID=job"), ("POST", "/api/lane/transfer/job-cancel")]
    private let plan = #"{"outcome":"planned","plan":{"format":{"name":"MOOT JSON","recognized":true},"candidateCount":2,"conflictCount":0,"invalidCount":0,"policyExclusionCount":0,"estimatedTransferCount":2,"executionPermitted":true,"planToken":"T"}}"#

    @Test func authorizationOriginAndBadBodiesNeverCall() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        for (method, path) in routes {
            #expect(try await loopbackHTTP(port: api.boundPort(), method: method, path: path).status == 401)
            let foreign = try await loopbackHTTP(port: api.boundPort(), method: method, path: path, headers: ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)", "Origin":"https://evil.example"])
            #expect(foreign.status == 403)
            if method == "POST" {
                let bad = try await loopbackHTTP(port: api.boundPort(), method: method, path: path, headers: LaneEstateRouteTestSupport.headers, body: Data(#"{"extra":"x"}"#.utf8))
                #expect(bad.status == 400)
                #expect(try LaneEstateRouteTestSupport.object(bad) == ["error":"invalid_request"] as NSDictionary)
            }
        }
        #expect(try await LaneEstateRouteTestSupport.calls(transport).isEmpty)
    }

    @Test func invalidPathsFileNamesAndUnofferedIDsNeverCall() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        let cases = [
            ("POST", "/api/lane/transfer/import-source", #"{"path":"secret-relative"}"#, "invalid_path"),
            ("POST", "/api/lane/transfer/import-plan", #"{"path":"secret-relative"}"#, "invalid_path"),
            ("POST", "/api/lane/transfer/export-destination", #"{"path":"secret-relative","fileName":"ok"}"#, "invalid_path"),
            ("POST", "/api/lane/transfer/export-destination", #"{"path":"secret-relative","fileName":"../bad"}"#, "invalid_file_name"),
            ("POST", "/api/lane/transfer/export-plan", #"{"path":"secret-relative","fileName":"../bad","scopeToken":"S"}"#, "invalid_file_name"),
            ("POST", "/api/lane/transfer/export-plan", #"{"path":"secret-relative","fileName":"ok","scopeToken":"S"}"#, "invalid_request"),
            ("POST", "/api/lane/transfer/import-execute", #"{"planToken":"T"}"#, "invalid_request"),
            ("POST", "/api/lane/transfer/export-execute", #"{"planToken":"T"}"#, "invalid_request"),
            ("GET", "/api/lane/transfer/job?jobID=job", "", "invalid_request"),
            ("POST", "/api/lane/transfer/job-cancel", #"{"jobID":"job"}"#, "invalid_request")
        ]
        for (method, path, body, error) in cases {
            let response = try await loopbackHTTP(port: api.boundPort(), method: method, path: path, headers: LaneEstateRouteTestSupport.headers, body: Data(body.utf8))
            #expect(response.status == 400)
            #expect(try LaneEstateRouteTestSupport.object(response) == ["error":error] as NSDictionary)
            #expect(!response.body.contains("secret-relative"))
        }
        #expect(try await LaneEstateRouteTestSupport.calls(transport).isEmpty)
    }

    @Test func sourceAndDestinationSendOnlyBookmarkArguments() async throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        for (path, name) in [("/api/lane/transfer/import-source", "moot_community_transfer_import_source"), ("/api/lane/transfer/export-destination", "moot_community_transfer_export_destination")] {
            let transport = LaneRouteSeamTransport()
            let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
            #expect(await client.connect(password: "password") == .connected)
            await transport.setAnswer(.communityResult(state: "{}"))
            try await api.start()
            let input = path.hasSuffix("import-source") ? ["path":folder.path] : ["path":folder.path, "fileName":"backup.json"]
            let body = try JSONSerialization.data(withJSONObject: input)
            let response = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: path, headers: LaneEstateRouteTestSupport.headers, body: body)
            #expect(response.status == 200)
            #expect(!response.body.contains(folder.path))
            let calls = try await LaneEstateRouteTestSupport.calls(transport)
            #expect(calls.count == 1)
            let params = try #require(calls.last?["params"] as? NSDictionary)
            #expect(params["name"] as? String == name)
            let arguments = try #require(params["arguments"] as? NSDictionary)
            let bookmark = try #require(arguments["bookmark"] as? String)
            #expect(Data(base64Encoded: bookmark)?.isEmpty == false)
            if path.hasSuffix("import-source") {
                #expect(Set(arguments.allKeys.compactMap { $0 as? String }) == ["bookmark", "displayName"])
                #expect(arguments["displayName"] as? String == folder.lastPathComponent)
            } else {
                #expect(Set(arguments.allKeys.compactMap { $0 as? String }) == ["bookmark", "fileName"])
                #expect(arguments["fileName"] as? String == "backup.json")
            }
            await api.stop()
        }
    }

    @Test func daemonBlockedDestinationAnswersFailedOutcome() async throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        await transport.setAnswer(.communityResult(state: #"{"outcome":"failed","reason":"daemon-blocked"}"#))
        try await api.start()
        defer { Task { await api.stop() } }
        let body = try JSONSerialization.data(withJSONObject: ["path":folder.path, "fileName":"backup.json"])
        let response = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/transfer/export-destination", headers: LaneEstateRouteTestSupport.headers, body: body)
        #expect(response.status == 200)
        #expect(try LaneEstateRouteTestSupport.object(response) == ["action":"export-destination", "outcome":"failed", "reason":"daemon-blocked"] as NSDictionary)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == 1)
    }

    @Test func offeredScopeAndExportPlanAllowExecution() async throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        await transport.setAnswer(.communityResult(state: #"{"scopes":[{"scopeToken":"eligible-all","candidateCount":2,"description":"All currently export-eligible records"}]}"#))
        let scopes = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/transfer/export-scopes", headers: LaneEstateRouteTestSupport.headers)
        #expect(scopes.status == 200)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).last?["params"] as? NSDictionary == ["name":"moot_community_transfer_export_scopes", "arguments":[:]] as NSDictionary)
        await transport.setAnswer(.communityResult(state: plan))
        let body = try JSONSerialization.data(withJSONObject: ["path":folder.path, "fileName":"backup.json", "scopeToken":"eligible-all"])
        let planned = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/transfer/export-plan", headers: LaneEstateRouteTestSupport.headers, body: body)
        #expect(planned.status == 200)
        #expect(!planned.body.contains(folder.path))
        let params = try #require(try await LaneEstateRouteTestSupport.calls(transport).last?["params"] as? NSDictionary)
        #expect(params["name"] as? String == "moot_community_transfer_export_plan")
        let arguments = try #require(params["arguments"] as? NSDictionary)
        #expect(Set(arguments.allKeys.compactMap { $0 as? String }) == ["bookmark", "fileName", "scopeToken"])
        #expect(arguments["fileName"] as? String == "backup.json")
        #expect(arguments["scopeToken"] as? String == "eligible-all")
        let bookmark = try #require(arguments["bookmark"] as? String)
        #expect(Data(base64Encoded: bookmark)?.isEmpty == false)
        await transport.setAnswer(.communityResult(state: "{}"))
        let execute = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/transfer/export-execute", headers: LaneEstateRouteTestSupport.headers, body: Data(#"{"planToken":"T"}"#.utf8))
        #expect(execute.status == 200)
        #expect(try LaneEstateRouteTestSupport.object(execute) == ["action":"export-execute"] as NSDictionary)
        let calls = try await LaneEstateRouteTestSupport.calls(transport)
        #expect(calls.count == 3)
        #expect(calls.last?["params"] as? NSDictionary == ["name":"moot_community_transfer_export_execute", "arguments":["planToken":"T"]] as NSDictionary)
    }

    @Test func offeredPlanAllowsExecuteAndSubmittedJobAllowsStatusAndCancel() async throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        let pathBody = try JSONSerialization.data(withJSONObject: ["path":folder.path])
        await transport.setAnswer(.communityResult(state: plan))
        let read = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/transfer/import-plan", headers: LaneEstateRouteTestSupport.headers, body: pathBody)
        #expect(read.status == 200)
        let planCall = try #require(try await LaneEstateRouteTestSupport.calls(transport).last?["params"] as? NSDictionary)
        #expect(planCall["name"] as? String == "moot_community_transfer_import_plan")
        let planArguments = try #require(planCall["arguments"] as? NSDictionary)
        #expect(Set(planArguments.allKeys.compactMap { $0 as? String }) == ["bookmark"])
        let bookmark = try #require(planArguments["bookmark"] as? String)
        #expect(Data(base64Encoded: bookmark)?.isEmpty == false)
        await transport.setAnswer(.communityResult(state: #"{"outcome":"submitted","jobID":"job"}"#))
        let execute = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/transfer/import-execute", headers: LaneEstateRouteTestSupport.headers, body: Data(#"{"planToken":"T"}"#.utf8))
        #expect(execute.status == 200)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).last?["params"] as? NSDictionary == ["name":"moot_community_transfer_import_execute", "arguments":["planToken":"T"]] as NSDictionary)
        await transport.setAnswer(.communityResult(state: #"{"outcome":"status","jobID":"job","jobState":{"state":"running","processed":1,"total":2,"title":"private title","content":"private content","text":"private text","path":"/private/path"}}"#))
        let status = try await loopbackHTTP(port: api.boundPort(), path: "/api/lane/transfer/job?jobID=job", headers: LaneEstateRouteTestSupport.headers)
        #expect(status.status == 200)
        #expect(!status.body.contains("private"))
        #expect(try await LaneEstateRouteTestSupport.calls(transport).last?["params"] as? NSDictionary == ["name":"moot_community_transfer_job_status", "arguments":["jobID":"job"]] as NSDictionary)
        await transport.setAnswer(.communityResult(state: "{}"))
        let cancel = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/transfer/job-cancel", headers: LaneEstateRouteTestSupport.headers, body: Data(#"{"jobID":"job"}"#.utf8))
        #expect(cancel.status == 200)
        #expect(try LaneEstateRouteTestSupport.object(cancel) == ["action":"job-cancel", "jobId":"job"] as NSDictionary)
        let calls = try await LaneEstateRouteTestSupport.calls(transport)
        #expect(calls.count == 4)
        #expect(calls.last?["params"] as? NSDictionary == ["name":"moot_community_transfer_job_cancel", "arguments":["jobID":"job"]] as NSDictionary)
    }

    @Test func planReadDuringHeldExecuteCannotOffer() async throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let transport = LaneRouteSeamTransport()
        let (beginnings, begun) = AsyncStream<Void>.makeStream()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport, laneVerbBegun: { begun.yield(()) })
        var verbs = beginnings.makeAsyncIterator()
        var parked = await transport.parked.makeAsyncIterator()
        #expect(await client.connect(password: "password") == .connected)
        _ = await verbs.next()
        try await api.start()
        defer { Task { await api.stop() } }
        let planBody = try JSONSerialization.data(withJSONObject: ["path":folder.path])
        let executeBody = Data(#"{"planToken":"T"}"#.utf8)
        let headers = LaneEstateRouteTestSupport.headers
        await transport.setAnswer(.communityResult(state: plan))
        let initial = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/transfer/import-plan", headers: headers, body: planBody)
        #expect(initial.status == 200)
        _ = await verbs.next()
        await transport.setAnswer(.communityResult(state: "{}"))
        await transport.holdNextToolCall()
        let execute = Task { try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/transfer/import-execute", headers: headers, body: executeBody) }
        _ = await parked.next()
        _ = await verbs.next()
        await transport.setAnswer(.communityResult(state: plan))
        await transport.holdNextToolCall()
        let read = Task { try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/transfer/import-plan", headers: headers, body: planBody) }
        _ = await verbs.next()
        await transport.releaseHeldCall()
        _ = await parked.next()
        #expect(try await execute.value.status == 200)
        await transport.releaseHeldCall()
        #expect(try await read.value.status == 200)
        let before = try await LaneEstateRouteTestSupport.calls(transport).count
        let denied = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/transfer/import-execute", headers: headers, body: executeBody)
        #expect(denied.status == 400)
        #expect(try LaneEstateRouteTestSupport.object(denied) == ["error":"invalid_request"] as NSDictionary)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == before)
        let fresh = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/transfer/import-plan", headers: headers, body: planBody)
        #expect(fresh.status == 200)
        await transport.setAnswer(.communityResult(state: "{}"))
        let accepted = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/transfer/import-execute", headers: headers, body: executeBody)
        #expect(accepted.status == 200)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == before + 2)
    }

    @Test func failedPlanReadClearsEarlierOffer() async throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        let body = try JSONSerialization.data(withJSONObject: ["path":folder.path])
        await transport.setAnswer(.communityResult(state: plan))
        let first = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/transfer/import-plan", headers: LaneEstateRouteTestSupport.headers, body: body)
        #expect(first.status == 200)
        #expect(!first.body.contains(folder.path))
        await transport.setAnswer(.toolRefusal(code: "denied", message: "private"))
        let refused = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/transfer/import-plan", headers: LaneEstateRouteTestSupport.headers, body: body)
        #expect(refused.status == 502)
        #expect(!refused.body.contains(folder.path))
        let execute = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/transfer/import-execute", headers: LaneEstateRouteTestSupport.headers, body: Data(#"{"planToken":"T"}"#.utf8))
        #expect(execute.status == 400)
        #expect(try LaneEstateRouteTestSupport.object(execute) == ["error":"invalid_request"] as NSDictionary)
        #expect(try await LaneEstateRouteTestSupport.calls(transport).count == 2)
    }
}
