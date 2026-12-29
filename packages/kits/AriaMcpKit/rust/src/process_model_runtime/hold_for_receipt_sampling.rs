#[cfg(all(any(test, feature="test-seams"), any(feature="arctic-selector", feature="native-classifier", feature="native-recall-compression")))]
pub fn hold_for_receipt_sampling() {
    if let Some(seconds) = std::env::var("MOOT_RECEIPT_HOLD_SECONDS").ok()
        .and_then(|text| text.parse::<u64>().ok()).filter(|seconds| (1..=600).contains(seconds)) {
        std::thread::sleep(std::time::Duration::from_secs(seconds));
    }
}
