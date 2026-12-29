// JobSidecar.swift
// The top-level structure of the transfer-jobs.json sidecar.

import Foundation

/// Top-level sidecar structure.
struct JobSidecar: Codable {
    var jobs: [String: PersistedJob]
    init() { jobs = [:] }
}
