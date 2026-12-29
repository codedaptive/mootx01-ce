// rootReason.swift
//
// Shared by the key-custody tests that are skipped under euid 0 (see `notRoot`).

import Testing

/// The reason the unreadable-file gates give when they are skipped under euid 0.
public let rootReason: Comment = "chmod 000 does not deny reads to root (euid 0)"
