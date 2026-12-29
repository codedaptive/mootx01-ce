// SQLiteConnection+CacheTempStore.swift
//
// The estate's optional page-cache size and temp-store choice, the last step
// of `applySetupPragmas()`.

import PersistenceKit

extension SQLiteConnection {
    /// `PRAGMA cache_size = <cacheSize>` when `cacheSize` is set (verbatim:
    /// positive is pages, negative KiB), then `PRAGMA temp_store = MEMORY` when
    /// `tempStore` is `.memory`. Nothing runs for nil and `.sqliteDefault`, so
    /// the engine's defaults stay.
    func applyCacheAndTempStore() throws {
        if let cacheSize {
            try exec("PRAGMA cache_size = \(cacheSize);")
        }
        if tempStore == .memory {
            try exec("PRAGMA temp_store = MEMORY;")
        }
    }
}
