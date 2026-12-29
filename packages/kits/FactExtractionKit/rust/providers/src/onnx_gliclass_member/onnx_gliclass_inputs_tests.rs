// codechi:test rit
use super::*;

const THIRD: f32 = 0.333_251_95;

fn window(ids: Vec<u32>, label_spans: Vec<(usize, usize)>) -> GliclassWindow {
    GliclassWindow { ids, label_spans, separator: 3 }
}

fn as_f32(planes: Vec<Vec<f16>>) -> Vec<Vec<f32>> {
    planes.into_iter().map(|plane| plane.into_iter().map(f16::to_f32).collect()).collect()
}

#[test]
fn onnx_gliclass_inputs_pads_the_ids_and_pools_the_label_spans_to_the_one_length() {
    let two_labels = window(vec![5000, 1, 2, 70, 3], vec![(0, 3), (3, 5)]);
    let id_planes = [
        vec![1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        vec![14.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        vec![8.0, 1.0, 2.0, 6.0, 3.0, 9.0],
        vec![1.0, 1.0, 1.0, 1.0, 1.0, 0.0],
    ];
    let first_pool = vec![
        1.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ];
    let average_pool = vec![
        THIRD, THIRD, THIRD, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.5, 0.5, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ];
    let planes_with = |pool: Vec<f32>| {
        let mut planes = id_planes.to_vec();
        planes.push(pool);
        Ok(planes)
    };
    let mut masked_planes = id_planes.to_vec();
    masked_planes.push(first_pool.clone());
    masked_planes.push(vec![0.0, 0.0, 0.0, 1.0, 1.0, 0.0]);
    let second_window = GliclassWindow { ids: vec![5000, 1, 2, 70], label_spans: vec![(0, 2)], separator: 2 };
    let second_planes = vec![
        vec![1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        vec![14.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        vec![8.0, 1.0, 2.0, 6.0, 9.0, 9.0],
        vec![1.0, 1.0, 1.0, 1.0, 0.0, 0.0],
        vec![1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        vec![0.0, 0.0, 1.0, 1.0, 0.0, 0.0],
    ];
    let padded_window = GliclassWindow { ids: vec![7, 8], label_spans: vec![(0, 1)], separator: 1 };
    let padded_planes = vec![
        vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        vec![7.0, 8.0, 9.0, 9.0, 9.0, 9.0],
        vec![1.0, 1.0, 0.0, 0.0, 0.0, 0.0],
        vec![1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        vec![0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
    ];
    let rows = [
        ("first pooling", two_labels.clone(), ClassTokenPooling::First, false, planes_with(first_pool)),
        ("average pooling", two_labels.clone(), ClassTokenPooling::Average, false, planes_with(average_pool)),
        ("ids past the length", window(vec![1; 7], vec![(0, 3)]), ClassTokenPooling::First, false,
            Err(RuntimeFailure::RequestLimitExceeded)),
        ("labels past max_labels", window(vec![1; 6], vec![(0, 1), (1, 2), (2, 3), (3, 4)]), ClassTokenPooling::First,
            false, Err(RuntimeFailure::RequestLimitExceeded)),
        ("mask from the separator", two_labels.clone(), ClassTokenPooling::First, true, Ok(masked_planes)),
        ("mask of a second window", second_window, ClassTokenPooling::First, true, Ok(second_planes)),
        ("mask zero over the padding", padded_window, ClassTokenPooling::First, true, Ok(padded_planes)),
    ];
    for (case, window, pooling, text_features, expected) in rows {
        assert_eq!(onnx_gliclass_inputs(&window, pooling, 6, 3, 9, text_features).map(as_f32), expected, "{case}");
    }
}
