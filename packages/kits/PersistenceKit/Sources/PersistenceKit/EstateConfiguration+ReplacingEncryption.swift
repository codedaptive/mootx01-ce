// EstateConfiguration+ReplacingEncryption.swift
//
// An `EstateConfiguration` with its encryption replaced.

import Foundation

extension EstateConfiguration {
    public func replacingEncryption(_ encryption: EstateEncryptionConfig) -> EstateConfiguration {
        EstateConfiguration(
            estateID: estateID,
            backend: backend,
            encryptionConfig: encryption,
            cacheConfig: cacheConfig,
            novelTokenTagger: novelTokenTagger,
            residencyHint: residencyHint,
            sqliteCacheSize: sqliteCacheSize,
            sqliteTempStore: sqliteTempStore,
            sqliteSynchronous: sqliteSynchronous
        )
    }
}
