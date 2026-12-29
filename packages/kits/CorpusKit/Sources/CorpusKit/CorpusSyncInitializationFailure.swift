// CorpusSyncInitializationFailure.swift
//
// The two failures `CorpusKitSync.enable` keeps when finalization and disable both fail.

enum CorpusSyncInitializationFailure: Error {
    case finalizationAndDisable(any Error, any Error)
}
