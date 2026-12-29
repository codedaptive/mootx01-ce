// manifest.swift
//
// Shared by the R-78 create and directory-scan tests.

import Foundation

/// An estate manifest in GeniusLocusKit's format recording `encryption`.
public func manifest(_ encryption: String) -> Data {
    Data(("{\"fileVersion\":1,\"name\":\"default\",\"schemaVersion\":1,"
        + "\"formatVersion\":{\"major\":1,\"minor\":8},\"encryption\":\"\(encryption)\","
        + "\"created\":\"2026-10-17T00:00:00Z\"}").utf8)
}
