// CommunityLANTests+Credentials.swift
//
// Credential rotation across stop/start, and near-valid tokens rejected (CORE-08).

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension CommunityLANTests {

    // MARK: Stop/start credential rotation
    //
    // stop awaits the accept loop's exit before returning, and the loop closes its listener
    // before it signals that exit. The next start therefore binds a fresh listener and
    // generates a new credential, and the old token (captured before stop) is rejected by the
    // new server.

    @Test("F7-T1: stop/start credential rotation — old token rejected after restart")
    func stopStartCredentialRotation() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        try scratch.writeLedger([("a", "rec-a", "normal", true, true)])

        let coord = scratch.makeCoordinator()
        try await withLANCoordinator(coord) {
            let accepting = AsyncStream<Void>.makeStream()
            defer { accepting.continuation.finish() }
            await coord._setTestAcceptingSignal { accepting.continuation.yield() }

            // First start: capture the endpoint and bearer token.
            let startResult1 = await coord.start()
            guard discriminator(startResult1) == "started" else {
                Issue.record("First start failed: \(startResult1)"); return
            }

            try await awaitAccepting(accepting.stream)

            // Capture the first token before stop.
            guard let oldToken = await coord.testToken() else {
                Issue.record("testToken nil after first start"); return
            }

            // stop must await the accept loop before returning.
            let stopResult = await coord.stop()
            #expect(discriminator(stopResult) == "stopped",
                    "stop must return stopped, got \(stopResult)")

            // Immediately start again — a new credential is generated.
            let acceptingAfterRestart = AsyncStream<Void>.makeStream()
            defer { acceptingAfterRestart.continuation.finish() }
            await coord._setTestAcceptingSignal { acceptingAfterRestart.continuation.yield() }
            let startResult2 = await coord.start()
            guard discriminator(startResult2) == "started",
                  let newEndpoint = stringField(startResult2, "endpoint") else {
                Issue.record("Second start failed: \(startResult2)"); return
            }

            let newToken = await coord.testToken()
            #expect(newToken != nil, "testToken must be non-nil after second start")
            #expect(newToken != oldToken,
                    "second start must produce a NEW credential, not recycle the old one")

            try await awaitAccepting(acceptingAfterRestart.stream)

            // Old token must be rejected by the new server (401 unauthorized).
            let (statusOldToken, _) = try httpGET(url: "\(newEndpoint)/records", token: oldToken)
            #expect(statusOldToken == 401,
                    "old token must be rejected after credential rotation, got \(statusOldToken)")

            // New token must be accepted.
            let (statusNewToken, _) = try httpGET(url: "\(newEndpoint)/records", token: newToken)
            #expect(statusNewToken == 200,
                    "new token must be accepted by the new server, got \(statusNewToken)")
        }
    }

    // MARK: Token comparison is functionally correct
    //
    // Wrong tokens must be rejected with 401, including near-valid ones. The production
    // comparison is constant-time SHA-256 digest equality (XOR|OR accumulation over 32 bytes,
    // no early exit); String == would short-circuit on the first differing byte.
    //
    // Constant-time behavior cannot be verified in a behavioral test. These checks confirm
    // correctness for near-valid inputs; the implementation review confirms the algorithm.

    @Test("F8-T1: token comparison — near-valid tokens are all rejected (constant-time fix)")
    func nearValidTokensRejected() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        try scratch.writeLedger([("a", "rec-a", "normal", true, true)])

        let coord = scratch.makeCoordinator()
        try await withLANCoordinator(coord) {
            let accepting = AsyncStream<Void>.makeStream()
            defer { accepting.continuation.finish() }
            await coord._setTestAcceptingSignal { accepting.continuation.yield() }
            let startResult = await coord.start()

            guard discriminator(startResult) == "started",
                  let endpoint = stringField(startResult, "endpoint"),
                  let validToken = await coord.testToken() else {
                Issue.record("start/token failed"); return
            }

            try await awaitAccepting(accepting.stream)

            // Near-valid tokens: one byte/character off from the real token.
            // All must return 401.
            //
            // Notes on excluded cases:
            //   - uppercased: Swift UUID tokens are already uppercase; uppercasing is a no-op.
            //   - " " + token: HTTP Bearer parsing skips over the leading space in the header
            //     value and extracts the token correctly — this is correct HTTP behavior,
            //     not a security flaw. The constant-time check is on the parsed token value.
            //   - token + " ": HTTP response parsing treats the token as ending at the space;
            //     the server never compares a token with a trailing space.
            // The cases below are genuine near-valid tokens and must all be rejected by the
            // constant-time comparison.
            let nearValidTokens: [String] = [
                String(validToken.dropFirst()),     // one char shorter at front
                String(validToken.dropLast()),      // one char shorter at end
                validToken + "x",                   // one char longer at end
                "x" + validToken,                   // one char longer at front
                validToken.lowercased(),            // case change (UUID is uppercase → lowercased differs)
            ]

            for badToken in nearValidTokens {
                let (status, _) = try httpGET(url: "\(endpoint)/records", token: badToken)
                #expect(status == 401,
                        "near-valid token '\(badToken.prefix(20))…' must be rejected with 401, got \(status)")
            }
        }
    }
}
