use crate::setup::bm25_overlay::{estate, words};
use crate::setup::inverted_index::{doclen_rows, termfreq_rows};
use corpus_kit::{Algorithm, AsideBuildOutcome, BM25Parameters, BM25ResidentIndex, TermFreqTable};
use std::collections::HashMap;
use std::sync::{mpsc, Arc};

#[test]
fn writes_during_the_build_are_replayed_and_rank_like_a_fresh_build() {
    let (_scratch, storage, store) = estate();
    let store = Arc::new(store);
    let mut writer = None;
    let outcome = store.seam_build_aside(&mut || {
        if writer.is_none() {
            let store = Arc::clone(&store);
            let (started, ready) = mpsc::channel();
            writer = Some(std::thread::spawn(move || {
                started.send(()).unwrap();
                store.index("during-one", &words(&["during", "common"])).unwrap();
                store.index("during-two", &words(&["during", "common"])).unwrap();
                store.index("a", &words(&["during", "blue"])).unwrap();
                store.remove("b").unwrap();
            }));
            ready.recv().unwrap();
        }
        true
    }).unwrap();
    let (index, token) = match outcome {
        AsideBuildOutcome::Built(index, token) => (index, token),
        _ => panic!("aside build did not complete"),
    };
    writer.unwrap().join().unwrap();
    for n in 0..100 {
        store.index(&format!("later-{n:03}"), &words(&["later", "common"])).unwrap();
    }
    assert!(store.seam_catch_up_and_publish(index, token));

    let mut frequencies = TermFreqTable::new();
    for (term, id, frequency) in termfreq_rows(&storage) {
        frequencies.entry(term).or_default().insert(id, usize::try_from(frequency).unwrap());
    }
    let lengths: HashMap<String, usize> = doclen_rows(&storage).into_iter()
        .map(|(id, length)| (id, usize::try_from(length).unwrap())).collect();
    let fresh = BM25ResidentIndex::new(&frequencies, &lengths);
    let parameters = BM25Parameters::default();
    let during = store.top_k(&words(&["during"]), 10, parameters, Algorithm::Wand).unwrap();
    assert_eq!(during.iter().map(|hit| hit.item_id.as_str()).collect::<Vec<_>>(),
               ["a", "during-one", "during-two"]);
    for terms in [words(&["during"]), words(&["common"]), words(&["blue", "green"]),
                  words(&["later", "during"]), words(&["oldonly"])] {
        for k in [1, 10, 200] {
            for algorithm in [Algorithm::Wand, Algorithm::BlockMaxWand] {
                assert_eq!(store.top_k(&terms, k, parameters, algorithm).unwrap(),
                           fresh.top_k(&terms, k, parameters, algorithm));
            }
            let allowed = |id: &str| id == "a" || id == "during-two" || id.starts_with("later-0");
            assert_eq!(store.top_k_within(&terms, k, parameters, &allowed).unwrap(),
                       fresh.top_k_within(&terms, k, parameters, &allowed));
        }
    }
}

#[test]
fn queries_answer_during_the_build_without_waiting() {
    let (_scratch, _storage, store) = estate();
    let mut calls = 0;
    let outcome = store.seam_build_aside(&mut || {
        calls += 1;
        let hits = store.top_k(&words(&["blue"]), 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
        assert_eq!(hits.iter().map(|hit| hit.item_id.as_str()).collect::<Vec<_>>(), ["d", "b"]);
        true
    }).unwrap();
    assert!(calls > 0);
    assert!(matches!(outcome, AsideBuildOutcome::Built(_, _)));
}

#[test]
fn give_way_discards_the_aside() {
    let (_scratch, _storage, store) = estate();
    let outcome = store.seam_build_aside(&mut || false).unwrap();
    assert!(matches!(outcome, AsideBuildOutcome::GaveWay));
    let hits = store.top_k(&words(&["blue"]), 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
    assert_eq!(hits.iter().map(|hit| hit.item_id.as_str()).collect::<Vec<_>>(), ["d", "b"]);
    let (index, token) = match store.seam_build_aside(&mut || true).unwrap() {
        AsideBuildOutcome::Built(index, token) => (index, token),
        _ => panic!("second aside build did not complete"),
    };
    assert!(store.seam_catch_up_and_publish(index, token));
}
