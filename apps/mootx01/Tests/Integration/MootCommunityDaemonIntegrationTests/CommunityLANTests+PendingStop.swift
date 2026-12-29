// CommunityLANTests+PendingStop.swift
//
// A start issued while a stop is in progress waits for that stop (CORE-08).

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

    // MARK: A start issued while a stop is in progress
    //
    // The old accept thread is held inside its accepting announcement, so the stop() issued
    // against it stays in progress until the thread is released. A start() is issued while
    // that stop is in progress, and then the thread is released. The test cannot observe
    // whether start() reaches the coordinator before or after the old loop exits, so it
    // claims only the outcome: stop() returns stopped, start() returns started, the new loop
    // serves the new token, and the old token gets 401.

    @Test("concurrent start waits for the pending stop")
    func concurrentStartWaitsForThePendingStop() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        try scratch.writeLedger([("a", "rec-a", "normal", true, true)])

        let coord = scratch.makeCoordinator()
        try await withLANCoordinator(coord) {
            let oldAccepting = AsyncStream<Void>.makeStream()
            defer { oldAccepting.continuation.finish() }
            let releaseOldThread = DispatchSemaphore(value: 0)
            // Runs on the old loop's dedicated thread, never on the pool. The 5 s bound
            // only frees that thread when the test fails before releasing it.
            await coord._setTestAcceptingSignal {
                oldAccepting.continuation.yield()
                _ = releaseOldThread.wait(timeout: .now() + 5)
            }
            let firstStart = await coord.start()
            guard discriminator(firstStart) == "started",
                  let oldToken = await coord.testToken() else {
                Issue.record("first start failed: \(firstStart)"); return
            }
            try await awaitAccepting(oldAccepting.stream)

            // Tasks rather than async let: a binding's implicit await at scope exit
            // cannot be bounded, and awaitBounded turns a stop() or start() that never
            // returns into a recorded Issue instead of a hung suite.
            let stopTask = Task { await coord.stop() }
            // stop() publishes .stopped in the actor turn that records its pending exit,
            // and the held thread keeps the stop in progress until it is released.
            try await awaitStatusStopped(coord)

            let newAccepting = AsyncStream<Void>.makeStream()
            defer { newAccepting.continuation.finish() }
            await coord._setTestAcceptingSignal { newAccepting.continuation.yield() }
            let startTask = Task { await coord.start() }
            releaseOldThread.signal()

            let stopped = try #require(await awaitBounded(stopTask),
                                       "stop() did not return within 5 seconds of the release")
            let started = try #require(await awaitBounded(startTask),
                                       "the start() issued during the stop did not return within 5 seconds")
            #expect(discriminator(stopped) == "stopped", "stop must return stopped, got \(stopped)")
            guard discriminator(started) == "started",
                  let newEndpoint = stringField(started, "endpoint"),
                  let newToken = await coord.testToken() else {
                Issue.record("the start issued during the stop failed: \(started)"); return
            }
            #expect(newToken != oldToken, "the start issued during the stop must mint a new credential")

            try await awaitAccepting(newAccepting.stream)

            let (statusNewToken, _) = try httpGET(url: "\(newEndpoint)/records", token: newToken)
            #expect(statusNewToken == 200,
                    "the new listener must serve the new token, got \(statusNewToken)")
            let (statusOldToken, _) = try httpGET(url: "\(newEndpoint)/records", token: oldToken)
            #expect(statusOldToken == 401,
                    "the old token must be rejected by the new listener, got \(statusOldToken)")
        }
    }
}
