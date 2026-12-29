import Foundation

/// Receives the selected-Tiny chain's observations (`FactExtractionObservation`)
/// in process. Called synchronously on the extracting task, so an observer
/// must return promptly; the chain's behaviour never depends on it. An
/// extractor without an observer reports nothing.
public protocol FactExtractionObserver: Sendable {
    func observe(_ observation: FactExtractionObservation)
}
