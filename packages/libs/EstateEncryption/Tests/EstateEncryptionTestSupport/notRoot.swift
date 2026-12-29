// notRoot.swift
//
// Shared by the key-custody tests that chmod an entry 000: root reads it anyway.

import Foundation

/// chmod 000 does not stop root from reading, so the unreadable-file gates
/// are void under euid 0. They are skipped there with `rootReason`.
public let notRoot = geteuid() != 0
