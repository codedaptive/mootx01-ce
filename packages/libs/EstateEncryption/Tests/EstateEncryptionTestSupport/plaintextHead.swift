// plaintextHead.swift
//
// Shared by the pre-encryption orphan tests (R-93).

import Foundation

/// The 16-byte plaintext SQLite magic (`SQLite format 3` and a NUL) followed by a few bytes.
/// The check never reads the aside's bytes, so these only give the aside the shape of the
/// plaintext file the swap moves aside.
public let plaintextHead = Data("SQLite format 3".utf8) + Data([0x00, 0x10, 0x00, 0x01, 0x01])
