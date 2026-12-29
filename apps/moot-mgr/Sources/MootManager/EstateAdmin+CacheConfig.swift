// EstateAdmin+CacheConfig.swift
//
// The cache configuration EstateAdmin applies to every estate it provisions,
// resolved from the process environment.

import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory

extension EstateAdmin {
    /// The default cache ceiling for a live estate when the environment does
    /// not override it: 64 MiB of hot-tier LRU. Sized as a sane working-set
    /// ceiling for an interactive single-estate resident host — large enough
    /// that the recall hot path stays in-cache, small enough to bound RSS.
    private static let defaultCacheCeilingBytes = 64 * 1024 * 1024

    /// Highest sensitivity level eligible for the cache. Level 2 is the maximum
    /// the cache contract permits — `EstateCacheConfig` hard-clamps Secret
    /// (level 3) out regardless. Caching levels 0–2 covers all non-Secret
    /// content; Secret rows always read through to storage.
    private static let defaultCacheSensitivityThreshold = 2

    /// Resolve the cache configuration from the process environment.
    ///
    /// The hot cache is ON by default for the live resident host. The environment
    /// can override:
    ///
    ///   - `MOOTX01_ESTATE_CACHE=0` (or `false`/`off`/`disabled`/`no`) → cache OFF.
    ///     Any other value (or an unset variable) leaves the cache ON.
    ///   - `MOOTX01_ESTATE_CACHE_BYTES=<int>` → override the byte ceiling.
    ///     Non-integer or absent values fall back to `defaultCacheCeilingBytes`.
    ///
    /// Reading `ProcessInfo.environment` here is a one-shot configuration read
    /// at engine construction, not a per-operation clock call — it does not
    /// violate the determinism rule (no `Date()`; the value is frozen at init).
    public static func resolveCacheConfig() -> EstateCacheConfig {
        let env = ProcessInfo.processInfo.environment
        let toggle = env["MOOTX01_ESTATE_CACHE"]?.lowercased()
        let enabled: Bool
        switch toggle {
        case "0", "false", "off", "disabled", "no":
            enabled = false
        default:
            // Unset or any other value → cache ON.
            enabled = true
        }
        let ceiling = env["MOOTX01_ESTATE_CACHE_BYTES"]
            .flatMap(Int.init) ?? defaultCacheCeilingBytes
        return EstateCacheConfig(
            enabled: enabled,
            ceilingBytes: ceiling,
            sensitivityThreshold: defaultCacheSensitivityThreshold
        )
    }
}
