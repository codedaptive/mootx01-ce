// IngestResult.swift
//
// Harness Memory Mode: one ingest outcome. Overview: HarnessMemoryPaths.swift.

import Foundation

/// Outcome of ingesting a single file from `~/.claude/projects/*/memory/`.
public struct IngestResult: Sendable {
    public let filePath: String
    public let projectSlug: String
    public let fileName: String
    public let outcome: Outcome
}
