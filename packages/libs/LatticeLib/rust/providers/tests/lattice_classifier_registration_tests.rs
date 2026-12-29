// codechi:test zit
use crate::support::descriptor;
use lattice_lib_providers::onnx_lattice_classifier_registration;

#[test]
fn onnx_registration_serves_only_the_onnx_architecture() {
    let registration = onnx_lattice_classifier_registration();
    assert_eq!(registration.name, "fdc-lattice-gliclass-onnx");
    let missing = "/nonexistent/lattice-classifier/tokenizer.json";
    let rows = [
        ("ONNX lattice classifier", "fdc-lattice-gliclass-onnx", "classification", true),
        ("Core AI lattice classifier", "fdc-lattice-gliclass-fgz-coreai", "classification", false),
        ("finder member", "gliclass-finder-member-v1", "classification", false),
        ("generation task", "fdc-lattice-gliclass-onnx", "generation", false),
    ];
    for (name, architecture, task, expected) in rows {
        assert_eq!((registration.matches)(&descriptor(architecture, task, missing)), expected, "{name}");
    }
}
