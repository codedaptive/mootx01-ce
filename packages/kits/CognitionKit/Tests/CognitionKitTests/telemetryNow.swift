// telemetryNow.swift
//
// The caller clock for every recipe run in the telemetry suites.

import Foundation

/// Fixed caller-supplied timestamp for every recipe run in the telemetry
/// suites. A fixed epoch keeps the runs deterministic. The caller-now NeuronKit
/// telemetry suites (§5, §5b) check that NeuronKit
/// telemetry carries exactly this value, not the wall clock.
let telemetryNow = Date(timeIntervalSince1970: 1_700_000_000)
