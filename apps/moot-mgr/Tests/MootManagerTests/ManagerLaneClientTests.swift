// ManagerLaneClientTests.swift
//
// Test file over 150 lines: one suite, continued in ManagerLaneClientTests+Exchange.swift
// (small-files rule 4 allows tests to 300).

import CryptoKit
import Foundation
import Testing
@testable import MootManager

@Suite
struct ManagerLaneClientTests {
    @Test func oversizedReplyIsBadResponse() async {
        let lane = FakeManagerLane()
        await lane.setMode(.tooLarge)
        let client = laneClient(lane)
        #expect(await client.connect(password: "password") == .failed(.badResponse))
        #expect(await lane.recorded().map(\.path) == ["/manager/auth/start"])
    }

    @Test func connectPingTransportFailureDoesNotHoldCredential() async {
        let reads = PortReads()
        let lane = FakeManagerLane()
        await lane.setMode(.pingUnreachable)
        let client = laneClient(lane, portReader: { reads.read() })
        #expect(await client.connect(password: "password") == .failed(.unreachable))
        #expect(await lane.recorded().map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp"])
        let portReads = reads.count
        #expect(await client.status() == .needsPassword)
        #expect(await lane.recorded().count == 3)
        #expect(reads.count == portReads)
    }

    @Test func connectPingUnavailableDoesNotHoldCredential() async {
        let reads = PortReads()
        let lane = FakeManagerLane()
        await lane.setMode(.pingUnavailable)
        let client = laneClient(lane, portReader: { reads.read() })
        #expect(await client.connect(password: "password") == .failed(.unavailable))
        #expect(await lane.recorded().map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp"])
        let portReads = reads.count
        #expect(await client.status() == .needsPassword)
        #expect(await lane.recorded().count == 3)
        #expect(reads.count == portReads)
    }

    @Test func finishTransportFailureDoesNotRetry() async throws {
        let lane = FakeManagerLane()
        await lane.setMode(.finishUnreachable)
        let client = laneClient(lane)
        let result = await client.connect(password: "password")
        #expect(result == .failed(.unreachable))
        guard case let .failed(error) = result else {
            Issue.record("Expected a failed connect")
            return
        }
        #expect(error.code == "lane_unreachable")
        #expect(await lane.recorded().map(\.path) == ["/manager/auth/start", "/manager/auth/finish"])
    }

    @Test(arguments: [
        (403, "setup_refused", ManagerLaneError.setupRefused),
        (401, "password_not_set", ManagerLaneError.passwordNotSet),
        (503, "unavailable", ManagerLaneError.unavailable),
        (400, "bad_request", ManagerLaneError.refused(status: 400, code: "bad_request"))
    ])
    func startRefusalMapping(example: (Int, String, ManagerLaneError)) async {
        let lane = FakeManagerLane()
        await lane.setMode(.startRefusal(example.0, example.1))
        let client = laneClient(lane)
        #expect(await client.connect(password: "password") == .failed(example.2))
        #expect(await lane.recorded().map(\.path) == ["/manager/auth/start"])
    }

    @Test func refusedSetupDoesNotHoldCredentialOrExchange() async {
        let reads = PortReads()
        let lane = FakeManagerLane()
        await lane.setMode(.setupRefused)
        let client = laneClient(lane, portReader: { reads.read() })
        #expect(await client.setUp(code: "code", password: "secret-password") == .failed(.setupRefused))
        #expect(await lane.recorded().map(\.path) == ["/manager/setup"])
        let portReads = reads.count
        #expect(await client.status() == .needsPassword)
        #expect(await lane.recorded().count == 1)
        #expect(reads.count == portReads)
    }

    @Test func finishThrottleOnStatusKeepsHeldKeys() async {
        let lane = FakeManagerLane()
        let client = laneClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.setMode(.finishThrottle, expire: true)
        #expect(await client.status() == .failed(.throttled(retryAfterSeconds: 7)))
        #expect(Array(await lane.recorded().dropFirst(3)).map(\.path) == ["/mcp", "/manager/auth/start", "/manager/auth/finish"])
        await lane.setMode(.success)
        #expect(await client.status() == .connected)
        #expect(Array(await lane.recorded().dropFirst(6)).map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp"])
    }

    @Test func setupRejectsShortPasswordBeforePortOrDerivation() async {
        let reads = PortReads()
        let passwords = PasswordInputs()
        let lane = FakeManagerLane()
        let client = laneClient(lane, portReader: { reads.read() }, derive: { passwords.derive($0, $1, $2) })
        #expect(await client.setUp(code: "setup-code", password: "12345678901") == .failed(.passwordTooShort))
        #expect(reads.count == 0)
        #expect(passwords.recorded.isEmpty)
        #expect(await lane.recorded().isEmpty)
    }

    @Test func freshStatusDoesNotReadPortOrSend() async {
        let reads = PortReads()
        let lane = FakeManagerLane()
        let client = laneClient(lane, portReader: { reads.read() })
        #expect(await client.status() == .needsPassword)
        #expect(reads.count == 0)
        #expect(await lane.recorded().isEmpty)
    }

    @Test func weakVerifierStopsBeforeFinish() async {
        let lane = FakeManagerLane()
        await lane.setMode(.weak)
        let client = laneClient(lane)
        #expect(await client.connect(password: "password") == .failed(.weakVerifier))
        #expect(await lane.recorded().map(\.path) == ["/manager/auth/start"])
    }

    @Test func badSignatureStopsBeforePingAndDoesNotHold() async {
        let lane = FakeManagerLane()
        await lane.setMode(.badSignature)
        let client = laneClient(lane)
        #expect(await client.connect(password: "password") == .failed(.daemonNotVerified))
        #expect(await lane.recorded().map(\.path) == ["/manager/auth/start", "/manager/auth/finish"])
        #expect(await client.status() == .needsPassword)
        #expect(await lane.recorded().count == 2)
    }

    @Test func badSignatureOnStatusSendsNoAuthorizationAndKeepsKeys() async {
        let lane = FakeManagerLane()
        let client = laneClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.setMode(.badSignature, expire: true)
        #expect(await client.status() == .failed(.daemonNotVerified))
        let requests = Array(await lane.recorded().dropFirst(3))
        #expect(requests.map(\.path) == ["/mcp", "/manager/auth/start", "/manager/auth/finish"])
        #expect(requests.first?.headers["Authorization"] == "Bearer session-1")
        #expect(requests.dropFirst().allSatisfy { !$0.headers.keys.contains { $0.lowercased() == "authorization" } })
        await lane.setMode(.success)
        #expect(await client.status() == .connected)
    }

    @Test func throttleCarriesRetryAfterAndKeepsCredential() async {
        let lane = FakeManagerLane()
        let client = laneClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.setMode(.throttled)
        #expect(await client.status() == .failed(.throttled(retryAfterSeconds: 30)))
        #expect(await lane.recorded().map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp"])
        await lane.setMode(.success)
        #expect(await client.status() == .connected)
        #expect(await lane.recorded().map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp", "/manager/auth/start", "/manager/auth/finish", "/mcp"])
        #expect(await lane.recorded().last?.headers["Authorization"] == "Bearer session-2")
    }

    @Test func busyCarriesRetryAfterAndKeepsCredential() async {
        let lane = FakeManagerLane()
        let client = laneClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.setMode(.busy)
        #expect(await client.status() == .failed(.busy(retryAfterSeconds: 1)))
        #expect(await lane.recorded().map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp"])
        await lane.setMode(.success)
        #expect(await client.status() == .connected)
        #expect(await lane.recorded().map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp", "/manager/auth/start", "/manager/auth/finish", "/mcp"])
        #expect(await lane.recorded().last?.headers["Authorization"] == "Bearer session-2")
    }

    @Test func refusalDropsHeldCredential() async {
        let lane = FakeManagerLane()
        let client = laneClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.setMode(.unauthorized, expire: true)
        #expect(await client.status() == .failed(.passwordWrong))
        #expect(await lane.recorded().map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp", "/manager/auth/start", "/manager/auth/finish"])
        #expect(await client.status() == .needsPassword)
        #expect(await lane.recorded().count == 6)
    }

    @Test func missingPortStopsBeforeTransport() async {
        let lane = FakeManagerLane()
        let client = laneClient(lane, portReader: { nil })
        #expect(await client.connect(password: "password") == .failed(.laneNotRunning))
        #expect(await lane.recorded().isEmpty)
    }

    @Test func changedSaltDropsCredentialBeforeFinish() async {
        let lane = FakeManagerLane()
        let client = laneClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.setMode(.stale, expire: true)
        #expect(await client.status() == .failed(.credentialStale))
        #expect(await lane.recorded().map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp", "/manager/auth/start"])
        #expect(await client.status() == .needsPassword)
        #expect(await lane.recorded().count == 5)
    }
}
