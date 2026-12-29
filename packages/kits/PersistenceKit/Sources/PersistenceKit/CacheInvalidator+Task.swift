// CacheInvalidator+Task.swift
//
// The root task that fans out one child per change stream and evicts the
// cache for each consumed change.

import Foundation
import MootProductIdentity
import OSLog

private let invalidatorLogger = Logger(
    subsystem: MootProductIdentity.Logging.subsystem,
    category: "CacheInvalidator"
)

extension CacheInvalidator {
    static func makeTask(
        cache: CachingRowStore,
        streams: [AsyncStream<TableChange>],
        consumption: Consumption
    ) -> Task<Void, Never> {
        let capturedCache = cache
        return Task.detached {
            await withTaskGroup(of: Void.self) { group in
                for stream in streams {
                    // Each child consumes an already-registered subscription
                    // and inherits cancellation from the root task.
                    group.addTask {
                        for await change in stream {
                            guard !Task.isCancelled else { break }
                            invalidatorLogger.debug(
                                "external invalidation \(change.table)/\(change.rowKey?.uuidString ?? "all")"
                            )
                            await capturedCache.invalidate(
                                table: change.table,
                                key: change.rowKey
                            )
                            await consumption.record()
                        }
                    }
                }
            }
            await consumption.finish()
        }
    }
}
