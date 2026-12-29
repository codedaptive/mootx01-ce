// LaunchAgentTests.swift
//
// Covers both the moot-mgr console LaunchAgent contract and the resident
// daemon plist/environment/path behavior: MootPaths helpers, the pure plist
// generator (LaunchAgent.makePlist + xmlEscape), daemon environment variables,
// daemon path resolution, and the filesystem behaviour of
// Installer.placeMgrBinary. The launchctl-invoking install/uninstall entry
// points are integration-verified manually (they mutate the user's launchd
// domain) and are not exercised here. Filesystem tests use a fresh
// UUID-named temp home per test, so the suite is safe under swift-testing's
// parallel execution.
// The tests live in LaunchAgentTests+<topic>.swift beside this file.

import Foundation
import Testing
@testable import MootInstallerCore

@Suite("LaunchAgent & placeMgrBinary")
struct LaunchAgentTests {}
