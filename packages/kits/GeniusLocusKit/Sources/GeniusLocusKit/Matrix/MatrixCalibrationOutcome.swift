// MatrixCalibrationOutcome.swift
//
// The outcome of one calibration observation. Per-model LLM calibration curves (cookbook §6.6);
// the curve and its decay model are described in MatrixCalibrationCurve.swift.

import Foundation

/// Outcome of one observation feeding the calibration curve.
public enum MatrixCalibrationOutcome: String, Sendable, Codable {
    case success
    case failure
}
