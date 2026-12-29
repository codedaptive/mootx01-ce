// telemetryCaptureNow.swift
//
// The capture instant for the telemetry suites' fixture drawers.

import Foundation

/// Fixed capture instant keeps fixture filing times deterministic.
let telemetryCaptureNow = Date(timeIntervalSince1970: 1_800_000_000)
