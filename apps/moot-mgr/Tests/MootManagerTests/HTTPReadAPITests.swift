// HTTPReadAPITests.swift
//
// The loopback HTTP read-API's pure guards, checked with no socket: the
// constant-time token compare, the Origin allow-list, and the connection gate's
// depth tracking and shed at cap. The Host header's loopback predicate is checked
// in HTTPRequestGateTests.swift. The tests that drive the real server over a
// loopback TCP connection are in the integration target's HTTPReadAPITests.swift,
// HTTPReadAPIAuthTests.swift and HTTPReadAPISSETests.swift.

import Testing
@testable import MootManager

// MARK: - Pure auth-helper unit tests (no socket)

struct HTTPAuthHelperTests {

    @Test("constant-time compare distinguishes equal/unequal")
    func constantTimeEqual() {
        #expect(HTTPReadAPI.constantTimeEqual("abcdef", "abcdef"))
        #expect(!HTTPReadAPI.constantTimeEqual("abcdef", "abcdeg"))
        #expect(!HTTPReadAPI.constantTimeEqual("abc", "abcd"))
    }

    @Test("Origin allow-list accepts loopback/absent, rejects cross-origin")
    func originAllowList() {
        #expect(HTTPReadAPI.isOriginAllowed(nil))
        #expect(HTTPReadAPI.isOriginAllowed(""))
        #expect(HTTPReadAPI.isOriginAllowed("http://127.0.0.1:8080"))
        #expect(HTTPReadAPI.isOriginAllowed("http://localhost:9000"))
        #expect(HTTPReadAPI.isOriginAllowed("http://[::1]:1234"))
        #expect(!HTTPReadAPI.isOriginAllowed("http://evil.example.com"))
        #expect(!HTTPReadAPI.isOriginAllowed("http://192.168.1.5"))
        // Loopback-prefix spoof: attacker registers localhost.evil (or
        // 127.0.0.1.evil) DNS-resolving to 127.0.0.1 — must be rejected.
        #expect(!HTTPReadAPI.isOriginAllowed("http://localhost.evil"))
        #expect(!HTTPReadAPI.isOriginAllowed("http://127.0.0.1.evil"))
        #expect(!HTTPReadAPI.isOriginAllowed("http://[::1].evil"))
        // Userinfo injection: localhost@evil.example — host is evil.example.
        #expect(!HTTPReadAPI.isOriginAllowed("http://localhost@evil.example"))
    }
}

// MARK: - Concurrency cap tests

// (a) MootMgrConnGate depth tracking and shed at cap (unit test — no socket).
// The server-level shed and slot-release tests, (b) and (c), are in the
// integration target's ConcurrencyCapTests.swift.

@Suite("Concurrency cap")
struct ConcurrencyCapTests {

    /// Gate unit test: depth tracking and shed behaviour without a real server.
    @Test("MootMgrConnGate tracks depth and sheds at cap")
    func connGateTracksDepthAndShedsAtCap() {
        let gate = MootMgrConnGate(maxConcurrent: 2)
        // Below cap: two enqueues succeed.
        #expect(gate.tryEnqueue(), "first slot")
        #expect(gate.tryEnqueue(), "second slot")
        #expect(gate.currentDepth == 2)
        // At cap: third enqueue fails (shed path).
        #expect(!gate.tryEnqueue(), "third should be shed — cap=2")
        #expect(gate.currentDepth == 2, "depth unchanged after shed")
        // Release one slot; now a new enqueue succeeds.
        gate.release()
        #expect(gate.currentDepth == 1)
        #expect(gate.tryEnqueue(), "slot freed by release")
        #expect(gate.currentDepth == 2)
        gate.release()
        gate.release()
        #expect(gate.currentDepth == 0)
    }
}
