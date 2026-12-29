// codechi:test zit
//! Padding a chunk of token lists, and of pairs, onto an inference shape.

use corpus_kit_providers::onnx_pair_inference::pad_pairs;
use corpus_kit_providers::onnx_span_inference::pad_chunk;
use corpus_kit_providers::pad_chunk_planes::pad_chunk_planes;

use super::support::*;

#[test]
fn a_chunk_pads_onto_its_shape_with_pad_ids_and_mask_zero() {
    let lists = [vec![101u32, 7592, 102], vec![101, 102], vec![101, 2088, 2003, 3835, 102]];
    let refs: Vec<&Vec<u32>> = lists.iter().collect();
    let (ids, mask) = pad_chunk(&refs, shape(16, 128), 0);
    assert_eq!((ids.len(), mask.len()), (16 * 128, 16 * 128));
    assert_eq!(&ids[0..5], &[101, 7592, 102, 0, 0]);
    assert_eq!(mask[0..5].iter().map(|m| m.to_f32()).collect::<Vec<_>>(), [1.0, 1.0, 1.0, 0.0, 0.0]);
    assert_eq!(&ids[128..130], &[101, 102]);
    assert_eq!(&ids[256..261], &[101, 2088, 2003, 3835, 102]);
    assert!(mask[3 * 128..].iter().all(|m| *m == half::f16::ZERO), "the rows past the chunk are all mask 0");
    assert!(ids[3 * 128..].iter().all(|&id| id == 0), "the rows past the chunk are all pad");
    let none: Vec<u32> = Vec::new();
    let empty: Vec<&Vec<u32>> = vec![&none];
    let (ids, mask) = pad_chunk(&empty, shape(1, 32), 7);
    assert_eq!(ids, vec![7; 32]);
    assert!(mask.iter().all(|m| *m == half::f16::ZERO));
}

#[test]
fn pairs_pad_with_segment_ids_and_the_top_vocabulary_id_survives() {
    use corpus_kit_providers::onnx_tokenizer::PairTokens;
    let long = PairTokens { ids: vec![101, 30521, 102, 9, 102], type_ids: vec![0, 0, 0, 1, 1] };
    let short = PairTokens { ids: vec![101, 102, 3, 102], type_ids: vec![0, 0, 1, 1] };
    let (ids, mask, types) = pad_pairs(&[&long, &short], shape(16, 128), 0);
    assert_eq!(&ids[0..6], &[101, 30521, 102, 9, 102, 0]);
    assert_eq!(&types[0..6], &[0, 0, 0, 1, 1, 0]);
    assert_eq!(mask[0..6].iter().map(|m| m.to_f32()).collect::<Vec<_>>(), [1.0, 1.0, 1.0, 1.0, 1.0, 0.0]);
    assert_eq!(&ids[128..133], &[101, 102, 3, 102, 0]);
    assert_eq!(&types[128..133], &[0, 0, 1, 1, 0]);
    assert!(ids[256..].iter().all(|&id| id == 0) && types[256..].iter().all(|&t| t == 0));
}

#[test]
fn chunk_planes_split_each_padded_id_into_base64_digits() {
    type Expected = Option<([[f32; 5]; 3], [f32; 5], usize)>;
    let rows: [(&str, Vec<Vec<u32>>, (usize, usize), Expected); 4] = [
        ("bert ids and the top vocabulary id", vec![vec![101, 7592, 102, 30521]], (1, 32),
            Some(([[0.0, 1.0, 0.0, 7.0, 0.0], [1.0, 54.0, 1.0, 28.0, 0.0], [37.0, 40.0, 38.0, 57.0, 0.0]], [1.0, 1.0, 1.0, 1.0, 0.0], 4))),
        ("rows past the chunk", vec![vec![101, 102], vec![7592]], (16, 128),
            Some(([[0.0, 0.0, 0.0, 0.0, 0.0], [1.0, 1.0, 0.0, 0.0, 0.0], [37.0, 38.0, 0.0, 0.0, 0.0]], [1.0, 1.0, 0.0, 0.0, 0.0], 256))),
        ("the largest id", vec![vec![8_388_607]], (1, 32),
            Some(([[2047.0, 0.0, 0.0, 0.0, 0.0], [63.0, 0.0, 0.0, 0.0, 0.0], [63.0, 0.0, 0.0, 0.0, 0.0]], [1.0, 0.0, 0.0, 0.0, 0.0], 1))),
        ("an id past the largest", vec![vec![101, 8_388_608]], (1, 32), None),
    ];
    for (name, lists, (r, l), expected) in rows {
        let refs: Vec<&Vec<u32>> = lists.iter().collect();
        let result = pad_chunk_planes(&refs, shape(r, l), 0);
        let Some((digits, mask_head, tail)) = expected else {
            assert!(result.is_err(), "{name}: refused");
            continue;
        };
        let (planes, mask) = result.unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let head = |values: &[half::f16]| values[0..5].iter().map(|v| v.to_f32()).collect::<Vec<_>>();
        for (plane, want) in planes.iter().zip(digits) {
            assert_eq!(plane.len(), r * l, "{name}");
            assert_eq!(head(plane), want, "{name}");
            assert!(plane[tail..].iter().all(|d| *d == half::f16::ZERO), "{name}: pad digits after {tail}");
        }
        assert_eq!(head(&mask), mask_head, "{name}");
        assert!(mask[tail..].iter().all(|m| *m == half::f16::ZERO), "{name}: mask 0 after {tail}");
    }
}
