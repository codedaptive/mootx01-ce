// MootManager+PerfHealth.swift: the payload builder for GET /api/perf-health.

import Foundation
import ObserverSink

extension MootManager {

    /// Maximum number of trend points returned in a perf-health payload.
    ///
    /// One trend point corresponds to one daily `EstatePerformanceHealthDuty`
    /// run, so 366 covers a full year of daily samples. The surface is
    /// display-only by locked decision D6 (docs/decisions/DECISION_OBSERVER_AGGREGATION_2026-08-14.md),
    /// with no general query surface, so a year of daily points is generous for any legitimate dashboard render
    /// while bounding the response size. Older points are dropped (newest
    /// kept) — see `perfHealthPayload`.
    private static let perfHealthMaxTrendPoints = 366

    // The 11 metric keys written by EstatePerformanceHealthDuty.
    // Source: NeuronKit/Sources/NeuronKit/Maintenance/EstatePerformanceHealthDuty.swift
    private static let perfHealthMetricNames: Set<String> = [
        "neuronkit.perf_health.ingest_p50_ms",
        "neuronkit.perf_health.ingest_p95_ms",
        "neuronkit.perf_health.cycle_vector_p50_ms",
        "neuronkit.perf_health.cycle_vector_p95_ms",
        "neuronkit.perf_health.cycle_novel_p50_ms",
        "neuronkit.perf_health.cycle_novel_p95_ms",
        "neuronkit.perf_health.cycle_novel_unbounded",
        "neuronkit.perf_health.cycle_dreamt_p50_ms",
        "neuronkit.perf_health.cycle_dreamt_p95_ms",
        "neuronkit.perf_health.cycle_dreamt_unbounded",
        "neuronkit.perf_health.ingest_sample_count",
    ]

    /// Build the `GET /api/perf-health` payload.
    ///
    /// Returns the most recent audit-derived performance-health sample and an
    /// ingest-p50 trend series (oldest first). Both are filtered to the given
    /// estate UUID when supplied. With no filter, data spans all estates.
    ///
    /// Bounded: the store query reads at most the
    /// newest `StatsStore.maxMetricRowsPerNamedQuery` rows (enforced both
    /// here and inside the store), and the trend series is capped at the
    /// newest `perfHealthMaxTrendPoints` points, so no request can drive
    /// unbounded work or an unbounded response regardless of store contents.
    ///
    /// Values originate in `PersistenceStatsSink` rows written by
    /// `EstatePerformanceHealthDuty` on a 24 h cadence. Expect at most
    /// one new trend point per estate per day.
    ///
    /// D6 (docs/decisions/DECISION_OBSERVER_AGGREGATION_2026-08-14.md) boundary:
    /// display only. No alerting, no general query surface.
    ///
    /// - Parameter estate: Estate UUID to filter by. `nil` returns data across
    ///   all estates (union of all duty runs).
    /// - Returns: A valid `PerfHealthPayload`. Returns `pending: true` when
    ///   the manager has not been started. Returns `latestSample: nil, trend: []`
    ///   when no samples have been written yet.
    // Deliberately one function rather than split helpers: the body is
    // sequential phases over ONE query result (guard → bounded query →
    // ascending re-sort → estate filter → build-latest-map → derive trend
    // anchor → build latest sample → build capped trend series), and each
    // later phase reads the same intermediate maps.
    // Splitting would thread three dictionaries through five signatures for
    // no clarity gain.
    public func perfHealthPayload(estate: String? = nil) async throws -> PerfHealthPayload {
        // Return pending when the manager has not been started (no store yet).
        // Callers get a valid payload with `pending` set rather than a 500.
        guard let store = try? statsStore() else {
            return PerfHealthPayload(pending: true, estate: estate,
                                     latestSample: nil, trend: [])
        }

        // Bounded query: fetch at most the store
        // cap of the NEWEST perf-health rows. The store returns them ts
        // descending when a limit is supplied, and clamps the limit again
        // internally, so the bound holds even if this constant drifts. Rows
        // are re-sorted ascending here because every phase below (latest-map
        // overwrite, trend build) assumes oldest-first order. Each row
        // carries an `estate` tag containing the estate UUID, written by
        // EstatePerformanceHealthDuty at duty-run time. Legitimate volume is
        // 11 rows/estate/day, so the cap only truncates a store flooded far
        // beyond real duty output — and truncation drops the OLDEST rows.
        let fetched = try await store.queryMetricsByNames(
            Self.perfHealthMetricNames,
            limit: StatsStore.maxMetricRowsPerNamedQuery
        )
        let rows = fetched.sorted { $0.ts < $1.ts }

        // Apply estate-UUID filter when requested.
        let filtered: [MetricRow]
        if let uuid = estate {
            filtered = rows.filter { $0.tags["estate"] == uuid }
        } else {
            filtered = rows
        }

        // Build name → latest MetricRow map: ascending order means the last row
        // per name is the most recent sample.
        var latestByName: [String: MetricRow] = [:]
        for row in filtered {
            latestByName[row.name] = row   // later iterations overwrite earlier
        }

        // Derive the current-sample timestamp from the ingest_p50_ms anchor row
        // (the first metric emitted per duty run). Fall back to the chronologically
        // latest row across any metric when ingest_p50_ms is absent.
        let anchorRow: MetricRow? =
            latestByName["neuronkit.perf_health.ingest_p50_ms"]
            ?? latestByName.values.sorted { $0.ts < $1.ts }.last

        let latestSample: PerfHealthSamplePayload? = anchorRow.map { anchor in
            PerfHealthSamplePayload(
                ts: Self.iso8601String(from: anchor.ts),
                ingestP50Ms:         latestByName["neuronkit.perf_health.ingest_p50_ms"]?.value,
                ingestP95Ms:         latestByName["neuronkit.perf_health.ingest_p95_ms"]?.value,
                cycleVectorP50Ms:    latestByName["neuronkit.perf_health.cycle_vector_p50_ms"]?.value,
                cycleVectorP95Ms:    latestByName["neuronkit.perf_health.cycle_vector_p95_ms"]?.value,
                cycleNovelP50Ms:     latestByName["neuronkit.perf_health.cycle_novel_p50_ms"]?.value,
                cycleNovelP95Ms:     latestByName["neuronkit.perf_health.cycle_novel_p95_ms"]?.value,
                cycleNovelUnbounded: latestByName["neuronkit.perf_health.cycle_novel_unbounded"]?.value,
                cycleDreamtP50Ms:    latestByName["neuronkit.perf_health.cycle_dreamt_p50_ms"]?.value,
                cycleDreamtP95Ms:    latestByName["neuronkit.perf_health.cycle_dreamt_p95_ms"]?.value,
                cycleDreamtUnbounded: latestByName["neuronkit.perf_health.cycle_dreamt_unbounded"]?.value,
                ingestSampleCount:   latestByName["neuronkit.perf_health.ingest_sample_count"]?.value
            )
        }

        // Build the ingest-p50 trend series from the ingest_p50_ms rows in
        // ascending (oldest-first) order, capped to the NEWEST
        // `perfHealthMaxTrendPoints` points (suffix of the ascending series)
        // so the payload size stays bounded regardless of store contents.
        let trendRows = filtered
            .filter { $0.name == "neuronkit.perf_health.ingest_p50_ms" }
            .suffix(Self.perfHealthMaxTrendPoints)
        let trend: [PerfHealthTrendPointPayload] = trendRows.map { row in
            PerfHealthTrendPointPayload(
                ts: Self.iso8601String(from: row.ts),
                ingestP50Ms: row.value
            )
        }

        return PerfHealthPayload(
            pending: false,
            estate: estate,
            latestSample: latestSample,
            trend: trend
        )
    }
}
