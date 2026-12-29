// codechi:test zit
//! `InferenceShape`: its names parse and print in the export's form.

use super::*;

#[test]
fn a_shape_parses_from_the_export_names_and_nothing_else_does() {
    assert_eq!(InferenceShape::from_entrypoint_name("r64_l128"), Some(shape(64, 128)));
    assert_eq!(shape(16, 256).entrypoint_name(), "r16_l256");
    for bad in ["main", "r_l32", "r0_l32", "r1_l", "r1l32", "x1_l32", "r1_l32x", "r1_l0"] {
        assert_eq!(InferenceShape::from_entrypoint_name(bad), None, "{bad}");
    }
    assert_eq!(InferenceShape::from_graph_file_name("ArcticEmbedS", "ArcticEmbedS-r16_l128.onnx"), Some(shape(16, 128)));
    assert_eq!(InferenceShape::from_graph_file_name("ArcticEmbedS", "ArcticEmbedS.weights"), None);
    assert_eq!(InferenceShape::from_graph_file_name("ArcticEmbedS", "Other-r16_l128.onnx"), None);
}
