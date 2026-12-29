// CorpusContentEngine+ReindexPublishSeams.swift
//
// Setters of the reindex publish test seams: `_armReindexKillBeforePublish`
// arms a one-shot stop just before the publish transaction, and
// `_setBeforeReindexPublish` installs the hook awaited there. The seams'
// stored state (`_reindexKillBeforePublish`, `_beforeReindexPublish`) and
// its documentation stay in the actor in CorpusContentEngine.swift.
//
// Tests: Tests/Integration/CorpusKitIntegrationTests/KilledRetrainBasisTests.swift
// and the reindex pass gate suites use them.

import Foundation

extension CorpusContentEngine {
    func _armReindexKillBeforePublish() {
        _reindexKillBeforePublish = true
    }
    func _setBeforeReindexPublish(_ hook: (@Sendable () async throws -> Void)?) {
        _beforeReindexPublish = hook
    }
}
