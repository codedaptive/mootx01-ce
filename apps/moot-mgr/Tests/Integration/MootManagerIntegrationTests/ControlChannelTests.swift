// ControlChannelTests.swift
//
// The gated control channel: the Unix domain socket is bound, then chmod'd to 0600 before listen;
// control verbs (monitoring on/off, set retention) applied over it mutate the
// store, and the change is reflected in /api/config.
//
// These tests drive a REAL UDS via a raw POSIX client socket (Network.framework
// has no convenient UDS client for a test, and a hand-rolled connect() keeps the
// test free of extra dependencies). The resident-host config resolution tests,
// which open no socket, are in the unit target's ControlChannelTests.swift.
//
// The suites sit one per file beside this one, and share the helpers in
// ControlChannelTestsHelpers.swift. This file holds the socket permission and
// control verb suites.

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

// MARK: - Socket permissions

struct ControlChannelPermissionTests {

    @Test("UDS is chmod'd to 0600 before listen (owner-only)")
    func socketModeIs0600() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        let host = try await controlChannelMakeStartedHost(socketPath: path)
        defer { Task { await host.stop() } }

        #expect(FileManager.default.fileExists(atPath: path))
        let attrs = try FileManager.default.attributesOfItem(atPath: path)
        let perms = (attrs[.posixPermissions] as? NSNumber)?.uint16Value ?? 0
        // After bind and chmod, the listening socket's permission bits are 0600.
        #expect(perms & 0o777 == 0o600)
    }

    @Test("stopping the host removes the socket file")
    func stopRemovesSocket() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        let host = try await controlChannelMakeStartedHost(socketPath: path)
        #expect(FileManager.default.fileExists(atPath: path))
        await host.stop()
        #expect(!FileManager.default.fileExists(atPath: path))
    }
}

// MARK: - Control verbs over UDS

struct ControlChannelVerbTests {

    @Test("monitoring on/off over UDS mutates the store and shows in /api/config")
    func monitoringVerbsOverUDS() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        let host = try await controlChannelMakeStartedHost(socketPath: path)
        defer { Task { await host.stop() } }
        let manager = host.managerHandle()

        // StatsStore seeds monitoring=ON by default on a fresh open.
        #expect(try await manager.isMonitoring() == true)

        let offResp = await udsRoundTrip(socketPath: path,
                                             request: "/api/control/monitoring/off\n")
        #expect(offResp.contains("\"ok\":true"))
        #expect(try await manager.isMonitoring() == false)

        let onResp = await udsRoundTrip(socketPath: path,
                                            request: "/api/control/monitoring/on\n")
        #expect(onResp.contains("\"ok\":true"))
        #expect(try await manager.isMonitoring() == true)
        let cfgOn = try await manager.configPayload()
        #expect(cfgOn.monitoringEnabled == true)
    }

    @Test("set retention over UDS updates the effective window and /api/config")
    func retentionVerbOverUDS() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        let host = try await controlChannelMakeStartedHost(socketPath: path)
        defer { Task { await host.stop() } }
        let manager = host.managerHandle()

        // Configured default window is 7200s.
        #expect(try await manager.configPayload().retentionSeconds == 7200)

        let resp = await udsRoundTrip(
            socketPath: path,
            request: "/api/control/retention\t{\"seconds\":3600}\n")
        #expect(resp.contains("\"ok\":true"))
        #expect(resp.contains("3600"))

        let cfg = try await manager.configPayload()
        #expect(cfg.retentionSeconds == 3600)
    }

    @Test("set retention rejects a non-positive window")
    func retentionRejectsNonPositive() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        let host = try await controlChannelMakeStartedHost(socketPath: path)
        defer { Task { await host.stop() } }

        let resp = await udsRoundTrip(
            socketPath: path,
            request: "/api/control/retention\t{\"seconds\":0}\n")
        #expect(resp.contains("\"ok\":false"))
        // Window unchanged.
        #expect(try await host.managerHandle().configPayload().retentionSeconds == 7200)
    }

    @Test("unknown verb over UDS returns ok:false")
    func unknownVerbOverUDS() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        let host = try await controlChannelMakeStartedHost(socketPath: path)
        defer { Task { await host.stop() } }

        let resp = await udsRoundTrip(socketPath: path,
                                          request: "/api/control/bogus\n")
        #expect(resp.contains("\"ok\":false"))
    }
}
