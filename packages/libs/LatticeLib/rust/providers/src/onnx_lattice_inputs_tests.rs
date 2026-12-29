// codechi:test rit
use half::f16;
use model_runtime_kit::RuntimeFailure;

use super::onnx_lattice_inputs;
use crate::lattice_classifier_shape::LatticeClassifierShape;
use crate::lattice_classifier_window::LatticeClassifierWindow;

const HIGH: usize = 0;
const MID: usize = 1;
const LOW: usize = 2;
const MASK: usize = 3;
const POOL: usize = 4;

#[test]
fn onnx_lattice_inputs_builds_the_five_fgz_planes() {
    let window = LatticeClassifierWindow {
        ids: vec![1, 50_368, 7, 50_368, 8, 50_369, 9],
        label_spans: vec![(1, 3), (3, 7)],
        separator: 5,
    };
    let planes = onnx_lattice_inputs(&window, LatticeClassifierShape::FGZ_CLASSIFIER).unwrap();
    assert_eq!(planes.iter().map(Vec::len).collect::<Vec<_>>(), [1024, 1024, 1024, 1024, 14 * 1024]);
    let rows: [(&str, usize, usize, f32); 25] = [
        ("id 1 high", HIGH, 0, 0.0),
        ("id 1 low", LOW, 0, 1.0),
        ("label marker high", HIGH, 1, 12.0),
        ("label marker mid", MID, 1, 19.0),
        ("label marker low", LOW, 1, 0.0),
        ("text marker high", HIGH, 5, 12.0),
        ("text marker mid", MID, 5, 19.0),
        ("text marker low", LOW, 5, 1.0),
        ("first padding high", HIGH, 7, 12.0),
        ("first padding mid", MID, 7, 17.0),
        ("first padding low", LOW, 7, 43.0),
        ("last padding high", HIGH, 1023, 12.0),
        ("last padding mid", MID, 1023, 17.0),
        ("last padding low", LOW, 1023, 43.0),
        ("mask first id", MASK, 0, 1.0),
        ("mask last id", MASK, 6, 1.0),
        ("mask first padding", MASK, 7, 0.0),
        ("mask last padding", MASK, 1023, 0.0),
        ("pool row 0 before span", POOL, 0, 0.0),
        ("pool row 0 span", POOL, 1, 0.5),
        ("pool row 0 span end", POOL, 2, 0.5),
        ("pool row 0 after span", POOL, 3, 0.0),
        ("pool row 1 span", POOL, 1024 + 3, 0.25),
        ("pool row 1 span end", POOL, 1024 + 6, 0.25),
        ("pool row 1 after span", POOL, 1024 + 7, 0.0),
    ];
    for (name, plane, index, expected) in rows {
        assert_eq!(planes[plane][index], f16::from_f32(expected), "{name}");
    }
    assert!(planes[POOL][2 * 1024..].iter().all(|value| *value == f16::ZERO), "pool rows 2..14 are zero");

    let over_length = LatticeClassifierWindow { ids: vec![1; 1025], label_spans: vec![(0, 1025)], separator: 1 };
    let over_capacity = LatticeClassifierWindow {
        ids: (0..16).collect(),
        label_spans: (0..15).map(|start| (start, start + 1)).collect(),
        separator: 15,
    };
    for (name, window) in [("1,025 ids", over_length), ("15 labels", over_capacity)] {
        assert_eq!(
            onnx_lattice_inputs(&window, LatticeClassifierShape::FGZ_CLASSIFIER).err(),
            Some(RuntimeFailure::ResourceDenied),
            "{name}"
        );
    }
}
