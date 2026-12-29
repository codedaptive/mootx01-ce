// cognitionTestMutexInstance.swift
//
// The one CognitionTestMutex each test-bundle process shares. Not named
// cognitionTestMutex.swift: on a case-insensitive volume that would clash with
// CognitionTestMutex.swift.

import Foundation

/// One lock per test-bundle process: each test bundle links its own copy of
/// this static support target, the unit and integration bundles never share a
/// process, and integration suites take only the shared mode.
package let cognitionTestMutex = CognitionTestMutex()
