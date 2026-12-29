// GeometryNormalizationTestHook.swift
//
// The test-only hook geometry normalization calls after creating its sibling file.

import Foundation

// MARK: - Test hook (nil in production)

/// Test-only hook: called immediately after the sibling file is created at 0600
/// and before the ATTACH. Set this in a test to observe or modify the sibling
/// during its creation window. Must remain nil in production.
///
/// nonisolated(unsafe) is correct here: the hook is set and cleared around
/// each test in a serialized test suite, so no concurrent access occurs.
/// A module-level global is used because Swift does not allow stored properties
/// in extensions on actor types.
public nonisolated(unsafe) var _geometryNormalizationTestHookAfterSiblingCreation: (@Sendable (URL) -> Void)? = nil
