// codechi:test zit
//! k equal to the population, through knn and through the brute scan.

use super::*;

#[test]
fn k_max_knn_returns_whole_population_in_order() {
    let mut mih = MIHIndex::new(MIHBandCount::M4);
    mih.add(key("item-a"), engram_payload(7, 0, 0, 0)).unwrap();
    mih.add(key("item-b"), engram_payload(0, 1, 0, 0)).unwrap();
    mih.add(key("item-c"), engram_payload(0, 0, 31, 0)).unwrap();
    mih.add(key("item-d"), engram_payload(0, 0, 0, 3)).unwrap();

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        mih.search(&zero_payload(), DenseMetric::HAMMING, usize::MAX, None)
    }));
    assert!(result.is_ok(), "search must not panic for k = usize::MAX");
    let hits = result.unwrap().unwrap();
    assert_eq!(
        hits.iter().map(|hit| (hit.key.item_id.as_str(), hit.raw_distance)).collect::<Vec<_>>(),
        vec![("item-b", 1), ("item-d", 2), ("item-a", 3), ("item-c", 5)],
    );
}

#[test]
fn k_max_brute_scan_returns_whole_population_in_order() {
    let mut mih = MIHIndex::new_with_budget(MIHBandCount::M4, Some(1));
    mih.add(key("item-a"), engram_payload(7, 0, 0, 0)).unwrap();
    mih.add(key("item-b"), engram_payload(0, 1, 0, 0)).unwrap();
    mih.add(key("item-c"), engram_payload(0, 0, 31, 0)).unwrap();
    mih.add(key("item-d"), engram_payload(0, 0, 0, 3)).unwrap();

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        mih.search(&zero_payload(), DenseMetric::HAMMING, usize::MAX, None)
    }));
    assert!(result.is_ok(), "search must not panic for k = usize::MAX");
    let hits = result.unwrap().unwrap();
    assert_eq!(
        hits.iter().map(|hit| (hit.key.item_id.as_str(), hit.raw_distance)).collect::<Vec<_>>(),
        vec![("item-b", 1), ("item-d", 2), ("item-a", 3), ("item-c", 5)],
    );
}

#[test]
fn ordinary_k_below_population_unchanged() {
    for mut mih in [
        MIHIndex::new(MIHBandCount::M4),
        MIHIndex::new_with_budget(MIHBandCount::M4, Some(1)),
    ] {
        mih.add(key("item-a"), engram_payload(7, 0, 0, 0)).unwrap();
        mih.add(key("item-b"), engram_payload(0, 1, 0, 0)).unwrap();
        mih.add(key("item-c"), engram_payload(0, 0, 31, 0)).unwrap();
        mih.add(key("item-d"), engram_payload(0, 0, 0, 3)).unwrap();

        let hits = mih.search(&zero_payload(), DenseMetric::HAMMING, 2, None).unwrap();
        assert_eq!(
            hits.iter().map(|hit| (hit.key.item_id.as_str(), hit.raw_distance)).collect::<Vec<_>>(),
            vec![("item-b", 1), ("item-d", 2)],
        );
    }
}
