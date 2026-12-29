// metricName.swift: the metric name of a StatSample, for the observer window and
// forward suites.

import IntellectusLib

/// Metric-name accessor for a StatSample (nil for non-metric variants).
/// Window assertions filter on a UNIQUE per-test name so a stray concurrent
/// sample that lands in the process-global window cannot corrupt the count.
func metricName(_ s: StatSample) -> String? {
    if case let .metric(name, _, _, _) = s { return name }
    return nil
}
