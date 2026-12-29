// TransportStub.swift
//
// MootInstallerCoreTests: the counting closure-injected transport the
// botLink transport-engine suites drive the engine with.

import Foundation

@testable import MootInstallerCore

/// Counting stub transport: plays the HTTP (or stdio) side, records every
/// frame sent, and replays canned responses in order. The invocation count
/// is the "stub server saw N requests" assertion.
final class TransportStub: @unchecked Sendable {
    private(set) var sentFrames: [String] = []
    private var responses: [[String: Any]?]
    private let lock = NSLock()

    init(responses: [[String: Any]?]) {
        self.responses = responses
    }

    var requestCount: Int {
        lock.lock(); defer { lock.unlock() }
        return sentFrames.count
    }

    func transport(kind: String = "http", endpoint: String? = "http://127.0.0.1:4242") -> BotLinkTransport {
        BotLinkTransport(kind: kind, endpoint: endpoint) { frame, _ in
            // withLock is the async-context-safe NSLock form (scoped, no
            // suspension inside the critical section).
            self.lock.withLock {
                self.sentFrames.append(frame)
                return self.responses.isEmpty ? nil : self.responses.removeFirst()
            }
        }
    }
}
