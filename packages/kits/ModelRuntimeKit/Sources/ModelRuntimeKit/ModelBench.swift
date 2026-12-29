import Foundation

/// The bench workload: a fixed number of calls to one hosted model, timed with
/// the clock it is given (the caller passes `ContinuousClock.now`; nothing here
/// reads a clock itself).
public enum ModelBench {
    /// `first` once (timed as the load), then `afterLoad` (where the
    /// executable starts its stack sample), then `item` for each input index,
    /// `repeats` times over `inputs`, and on over the inputs until the items
    /// have run `minimumSeconds` (so a stack sample of that length sees them
    /// run); every throw counted, the first kept. No inputs is one failure.
    public static func run(model: String, kind: String, inputs: Int, repeats: Int, host: ModelHost,
                           now: @Sendable () -> ContinuousClock.Instant, minimumSeconds: Double = 0,
                           afterLoad: () async -> Void = {},
                           first: () async throws -> Void, item: (Int) async throws -> Void) async -> ModelBenchReport {
        guard inputs > 0 else {
            return ModelBenchReport(model: model, kind: kind, inputs: 0, repeats: repeats, loadSeconds: nil, items: 0,
                                    msPerItemMedian: nil, msPerItemP95: nil, failures: 1, firstFailure: "no inputs",
                                    loadState: await host.loadStates())
        }
        var failures = 0
        var firstFailure: String?
        let failed = { (error: any Error) in
            failures += 1
            if firstFailure == nil { firstFailure = String(describing: error) }
        }
        let loadStart = now()
        var loadSeconds: Double?
        do {
            try await first()
            loadSeconds = seconds(now() - loadStart)
        } catch {
            failed(error)
        }
        if loadSeconds != nil { await afterLoad() }
        var timings: [Double] = []
        let product = inputs.multipliedReportingOverflow(by: max(repeats, 0))
        let planned = loadSeconds == nil ? 0 : (product.overflow ? Int.max : product.partialValue)
        let itemsStart = now()
        var count = 0
        while loadSeconds != nil, count < planned || seconds(now() - itemsStart) < minimumSeconds {
            let start = now()
            do {
                try await item(count % inputs)
                timings.append(milliseconds(now() - start))
            } catch {
                failed(error)
            }
            count += 1
        }
        return ModelBenchReport(
            model: model, kind: kind, inputs: inputs, repeats: repeats, loadSeconds: loadSeconds, items: count,
            msPerItemMedian: percentile(timings, 0.5), msPerItemP95: percentile(timings, 0.95),
            failures: failures, firstFailure: firstFailure, loadState: await host.loadStates())
    }

    /// The nearest-rank percentile of `values` (`fraction` in 0...1); nil when empty.
    public static func percentile(_ values: [Double], _ fraction: Double) -> Double? {
        guard !values.isEmpty else { return nil }
        let sorted = values.sorted()
        let rank = Int((fraction * Double(sorted.count)).rounded(.up))
        return sorted[min(max(rank, 1), sorted.count) - 1]
    }

    /// Span encoder `model` over `texts`, one text per call (`span` entry).
    public static func encoder(host: ModelHost, model: String, texts: [String], repeats: Int,
                               now: @Sendable () -> ContinuousClock.Instant, minimumSeconds: Double = 0,
                               afterLoad: () async -> Void = {}) async -> ModelBenchReport {
        await run(model: model, kind: "encoder", inputs: texts.count, repeats: repeats, host: host, now: now,
                  minimumSeconds: minimumSeconds, afterLoad: afterLoad,
                  first: { _ = try await host.encode(model: model, kind: .span, texts: [texts[0]]) },
                  item: { _ = try await host.encode(model: model, kind: .span, texts: [texts[$0]]) })
    }

    /// Pair scorer `model` over `pairs`, one pair per call.
    public static func pair(host: ModelHost, model: String, pairs: [(query: String, passage: String)], repeats: Int,
                            now: @Sendable () -> ContinuousClock.Instant, minimumSeconds: Double = 0,
                            afterLoad: () async -> Void = {}) async -> ModelBenchReport {
        await run(model: model, kind: "pair", inputs: pairs.count, repeats: repeats, host: host, now: now,
                  minimumSeconds: minimumSeconds, afterLoad: afterLoad,
                  first: { _ = try await host.score(model: model, query: pairs[0].query, passages: [pairs[0].passage]) },
                  item: { _ = try await host.score(model: model, query: pairs[$0].query, passages: [pairs[$0].passage]) })
    }

    /// Loads the package `descriptor` through the host (the timed load), passing
    /// `judgeTemplateSHA256` as the judge template digest, or `nil` for a non-judge
    /// package; then classifies `requests` one per call.
    public static func classifier(host: ModelHost, descriptor: ModelPackageDescriptor, judgeTemplateSHA256: String?,
                                  requests: [ClassificationRequest], repeats: Int,
                                  now: @Sendable () -> ContinuousClock.Instant, minimumSeconds: Double = 0,
                                  afterLoad: () async -> Void = {}) async -> ModelBenchReport {
        await run(model: descriptor.packageID, kind: "classifier", inputs: requests.count, repeats: repeats, host: host,
                  now: now, minimumSeconds: minimumSeconds, afterLoad: afterLoad,
                  first: { _ = try await host.loadBackend(descriptor, judgeTemplateSHA256: judgeTemplateSHA256) },
                  item: { _ = try await host.classify(packageID: descriptor.packageID, requests[$0]) })
    }

    private static func seconds(_ duration: Duration) -> Double {
        let (whole, attoseconds) = duration.components
        return Double(whole) + Double(attoseconds) / 1e18
    }

    private static func milliseconds(_ duration: Duration) -> Double {
        let (whole, attoseconds) = duration.components
        return Double(whole) * 1000 + Double(attoseconds) / 1e15
    }
}
