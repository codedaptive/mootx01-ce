// ControlChannelBOMTests.swift
//
// A byte order mark before a verb, over a real UDS.

import Testing
import Foundation
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

// MARK: - Byte order mark before a verb

@Suite("ControlChannel — byte order mark before a verb")
struct ControlChannelBOMTests {

    // Contract under test: a byte order mark (EF BB BF, U+FEFF) at the start of the
    // request line is valid UTF-8, so a strict decode keeps it as the line's first
    // character. The line then names no known verb, so the reply is the unknown-verb
    // result (ok:false) and monitoring does not change. A decode that strips the mark
    // runs the real monitoring/off verb instead, and the state checks below catch that
    // as monitoring turning OFF.
    //
    // The verb is the full shipped path, so a stripped-mark decode reaches a real verb
    // and the vector separates the two decodes. The Rust twin is in the Rust port's
    // own test files.

    @Test("a BOM-prefixed verb line gets the unknown-verb reply and leaves monitoring on",
          .timeLimit(.minutes(1)))
    func bomPrefixedRequestLineIsRefusedAsUnknownVerb() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        let host = try await controlChannelMakeStartedHost(socketPath: path)
        let manager = host.managerHandle()

        // A fresh store seeds monitoring ON (ObserverSink AGENTS.md), so monitoring/off would change state.
        #expect(try await manager.isMonitoring() == true)

        // The mark, the verb's full path, then the newline terminator.
        let reply = await udsRoundTrip(socketPath: path,
                                       request: "\u{FEFF}/api/control/monitoring/off\n")

        // The reply is the unknown-verb answer. A silent close is a failure here.
        #expect(reply.contains("\"ok\":false"))
        #expect(reply.contains("unknown control verb"))
        // The verb did not run: monitoring is still ON.
        #expect(try await manager.isMonitoring() == true)

        // A plain verb on a new connection is answered, and it disables monitoring.
        let followUp = await udsRoundTrip(socketPath: path,
                                          request: "/api/control/monitoring/off\n")
        #expect(followUp.contains("\"ok\":true"))
        #expect(try await manager.isMonitoring() == false)

        await host.stop()
    }

    @Test("a BOM-prefixed verb at EOF gets the unknown-verb reply and leaves monitoring on",
          .timeLimit(.minutes(1)))
    func bomPrefixedRequestAtEOFIsRefusedAsUnknownVerb() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        let host = try await controlChannelMakeStartedHost(socketPath: path)
        let manager = host.managerHandle()

        // A fresh store seeds monitoring ON (ObserverSink AGENTS.md), so monitoring/off would change state.
        #expect(try await manager.isMonitoring() == true)

        // The mark and the verb's full path. No newline.
        let reply = await udsRoundTrip(socketPath: path,
                                       request: "\u{FEFF}/api/control/monitoring/off",
                                       halfCloseWrite: true)

        // The EOF line takes the same path as a newline-terminated one.
        #expect(reply.contains("\"ok\":false"))
        #expect(reply.contains("unknown control verb"))
        #expect(try await manager.isMonitoring() == true)

        // A plain verb on a new connection is answered, and it disables monitoring.
        let followUp = await udsRoundTrip(socketPath: path,
                                          request: "/api/control/monitoring/off\n")
        #expect(followUp.contains("\"ok\":true"))
        #expect(try await manager.isMonitoring() == false)

        await host.stop()
    }
}
