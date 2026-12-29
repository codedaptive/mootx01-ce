// LaunchctlScratchHomeBehaviourTests.swift
//
// B0–B10: behaviour on a scratch home. The tests live in
// LaunchctlScratchHomeBehaviourTests+<behaviour>.swift beside this file.
// Part of the launchctl-isolation tests: the policy, coverage and file invariant
// are described in LaunchctlIsolationTestsSupport.swift.

#if os(macOS)

import Foundation
import Testing
@testable import MootInstallerCore

// MARK: - Scratch-home behaviour

@Suite("LaunchAgent launchctl isolation: scratch-home behaviour")
struct LaunchctlScratchHomeBehaviourTests {}

#endif
