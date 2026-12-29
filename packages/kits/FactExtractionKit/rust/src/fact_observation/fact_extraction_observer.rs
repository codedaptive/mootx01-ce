use super::FactExtractionObservation;

/// Receives the selected-Tiny chain's observations in process. Called
/// synchronously on the extracting thread, so an observer must return
/// promptly; the chain's behaviour never depends on it. An extractor without
/// an observer reports nothing. Swift: `FactExtractionObserver`.
pub trait FactExtractionObserver: Send + Sync {
    fn observe(&self, observation: &FactExtractionObservation);
}
