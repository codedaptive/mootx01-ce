// CapturedText.swift
//
// The text one stream of a bound `Mootx01Output` writer received, appended from any
// task. MultiEstateMountCLI's runs and captures bind one per stream.

import Foundation

final class CapturedText: @unchecked Sendable {
    private let lock = NSLock()
    private var text = ""

    func append(_ more: String) { lock.withLock { text += more } }
    var value: String { lock.withLock { text } }
}
