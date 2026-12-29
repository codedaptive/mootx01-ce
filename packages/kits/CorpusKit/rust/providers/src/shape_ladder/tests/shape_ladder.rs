// codechi:test rit
//! `ShapeLadder`: the ladder read from names, the pick rule, the plan and
//! `run_planned`.

use super::*;

#[test]
fn the_ladder_is_read_from_names_shortest_first_other_names_ignored() {
    let ladder = ShapeLadder::from_entrypoint_names(PRODUCT_NAMES.iter().copied().chain(["main"])).unwrap();
    let names: Vec<String> = ladder.shapes().iter().map(InferenceShape::entrypoint_name).collect();
    assert_eq!(names, ["r1_l32", "r1_l64", "r16_l128", "r64_l128", "r16_l256", "r1_l512"]);
    assert_eq!(ladder.smallest(), shape(1, 32));
    assert_eq!((ladder.max_rows(), ladder.max_length()), (64, 512));
    assert_eq!(ladder, product());
    assert!(matches!(ShapeLadder::from_entrypoint_names(["main"]), Err(EncoderError::LoadFailed(_))));
    assert!(matches!(ShapeLadder::from_entrypoint_names([]), Err(EncoderError::LoadFailed(_))));
    let files = ["ArcticEmbedS-r1_l32.onnx", "ArcticEmbedS-r64_l128.onnx", "ArcticEmbedS.weights"];
    let from_files = ShapeLadder::from_graph_file_names("ArcticEmbedS", files).unwrap();
    assert_eq!(from_files.shapes(), &[shape(1, 32), shape(64, 128)]);
}

#[test]
fn the_smallest_shape_that_holds_a_chunk_shortest_length_then_fewest_rows() {
    let ladder = product();
    assert_eq!(ladder.shape_holding(1, 20), Some(shape(1, 32)));
    assert_eq!(ladder.shape_holding(1, 32), Some(shape(1, 32)));
    assert_eq!(ladder.shape_holding(1, 33), Some(shape(1, 64)));
    assert_eq!(ladder.shape_holding(1, 64), Some(shape(1, 64)));
    assert_eq!(ladder.shape_holding(1, 65), Some(shape(16, 128)), "a lone input of 65 to 128 takes 16×128, not 1×512");
    assert_eq!(ladder.shape_holding(2, 20), Some(shape(16, 128)));
    assert_eq!(ladder.shape_holding(16, 128), Some(shape(16, 128)));
    assert_eq!(ladder.shape_holding(17, 100), Some(shape(64, 128)));
    assert_eq!(ladder.shape_holding(16, 129), Some(shape(16, 256)));
    assert_eq!(ladder.shape_holding(16, 256), Some(shape(16, 256)));
    assert_eq!(ladder.shape_holding(1, 257), Some(shape(1, 512)));
    assert_eq!(ladder.shape_holding(2, 300), None, "nothing holds two inputs above 256");
    assert_eq!(ladder.shape_holding(65, 10), None);
    assert_eq!(ladder.shape_holding(17, 129), None);
    assert_eq!((ladder.capacity_for_length(128), ladder.capacity_for_length(129)), (64, 16));
    assert_eq!((ladder.capacity_for_length(257), ladder.capacity_for_length(513)), (1, 0));
}

#[test]
fn queries_ride_one_by_32_and_one_by_64_at_the_boundaries() {
    let ladder = product();
    let one = |count| ladder.plan(&[count]).unwrap()[0].shape;
    assert_eq!(one(20), shape(1, 32));
    assert_eq!(one(32), shape(1, 32));
    assert_eq!(one(33), shape(1, 64));
    assert_eq!(one(64), shape(1, 64));
    assert_eq!(one(65), shape(16, 128));
    assert_eq!(one(128), shape(16, 128));
    assert_eq!(one(129), shape(16, 256));
    assert_eq!(one(256), shape(16, 256));
    assert_eq!(one(257), shape(1, 512));
    assert_eq!(one(512), shape(1, 512));
    assert_eq!(one(0), shape(1, 32), "an empty input is planned as one position");
}

#[test]
fn sixty_four_spans_within_128_ride_one_chunk_and_sixty_five_make_two() {
    let ladder = product();
    let counts: Vec<usize> = (0..64).map(|i| 3 + (i * 7) % 120).collect();
    let plan = ladder.plan(&counts).unwrap();
    assert_eq!(plan.len(), 1);
    assert_eq!(plan[0].shape, shape(64, 128));
    let sorted: Vec<usize> = plan[0].indices.iter().map(|&i| counts[i]).collect();
    let mut expected = counts.clone();
    expected.sort();
    assert_eq!(sorted, expected);
    let sixty_five = vec![50usize; 65];
    let plan = ladder.plan(&sixty_five).unwrap();
    assert_eq!(plan.iter().map(|c| c.shape).collect::<Vec<_>>(), [shape(64, 128), shape(1, 64)]);
    assert_eq!((plan[0].indices.len(), plan[1].indices.len()), (64, 1));
}

#[test]
fn rerank_pairs_sixteen_and_seventeen_rows_and_the_long_tail() {
    let ladder = product();
    let within128 = ladder.plan(&[100; 16]).unwrap();
    assert_eq!((within128.len(), within128[0].shape), (1, shape(16, 128)));
    let seventeen = ladder.plan(&[100; 17]).unwrap();
    assert_eq!((seventeen.len(), seventeen[0].shape), (1, shape(64, 128)), "17 rows within 128 take 64×128");
    let mut counts = vec![100usize; 13];
    counts.extend([200, 250, 90]);
    let within256 = ladder.plan(&counts).unwrap();
    assert_eq!((within256.len(), within256[0].shape), (1, shape(16, 256)));
    let seventeen_long = ladder.plan(&[200; 17]).unwrap();
    assert_eq!(seventeen_long.iter().map(|c| c.shape).collect::<Vec<_>>(), [shape(16, 256), shape(16, 256)]);
    assert_eq!((seventeen_long[0].indices.len(), seventeen_long[1].indices.len()), (16, 1));
    let mut counts = vec![100usize; 14];
    counts.extend([300, 400]);
    let tail = ladder.plan(&counts).unwrap();
    assert_eq!(tail.iter().map(|c| c.shape).collect::<Vec<_>>(), [shape(16, 128), shape(1, 512), shape(1, 512)]);
    assert_eq!(tail[0].indices.len(), 14);
    assert_eq!((tail[1].indices.as_slice(), tail[2].indices.as_slice()), (&[14][..], &[15][..]));
}

#[test]
fn a_shuffled_batch_comes_back_in_input_order_and_the_long_input_rides_alone() {
    let ladder = product();
    let mut counts: Vec<usize> = (0..64).map(|i| 3 + (i * 7) % 20).collect();
    counts.insert(31, 400);
    let mut seen: Vec<(usize, InferenceShape)> = Vec::new();
    let items: Vec<(usize, usize)> = counts.iter().copied().enumerate().collect();
    let results = ladder
        .run_planned(&items, |item| item.1, |chunk, shape| {
            seen.push((chunk.len(), shape));
            Ok(chunk.iter().map(|item| format!("item {}", item.0)).collect())
        })
        .unwrap();
    let expected: Vec<String> = (0..counts.len()).map(|i| format!("item {i}")).collect();
    assert_eq!(results, expected);
    assert_eq!(seen, [(64, shape(64, 128)), (1, shape(1, 512))]);
}

#[test]
fn too_long_and_wrong_counts_are_inference_errors() {
    let ladder = product();
    assert!(matches!(ladder.plan(&[10, 513]), Err(EncoderError::InferenceFailed(_))));
    let items = [1usize, 2, 3];
    let short = ladder.run_planned(&items, |&n| n, |chunk, _| Ok(chunk.iter().take(chunk.len() - 1).map(|n| **n).collect::<Vec<usize>>()));
    assert!(matches!(short, Err(EncoderError::InferenceFailed(_))));
}

#[test]
fn every_plan_stays_on_the_ladder() {
    let ladder = product();
    // A small LCG keeps the sweep deterministic.
    let mut seed: u64 = 11;
    let mut next = move |bound: usize| -> usize {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((seed >> 33) as usize) % bound
    };
    for _ in 0..200 {
        let count = 1 + next(100);
        let counts: Vec<usize> = (0..count).map(|_| next(513)).collect();
        let plan = ladder.plan(&counts).unwrap();
        let mut covered: Vec<usize> = plan.iter().flat_map(|c| c.indices.iter().copied()).collect();
        covered.sort();
        assert_eq!(covered, (0..count).collect::<Vec<_>>());
        for chunk in &plan {
            assert!(ladder.shapes().contains(&chunk.shape));
            assert!(chunk.indices.len() <= chunk.shape.rows);
            assert!(chunk.indices.iter().all(|&i| counts[i].max(1) <= chunk.shape.length));
        }
    }
}
