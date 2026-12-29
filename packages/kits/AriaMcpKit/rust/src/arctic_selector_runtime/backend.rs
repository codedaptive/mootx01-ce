use fact_extraction_kit_providers::{OnnxArcticMember, OnnxArcticSelector};

pub(super) enum Backend {
    Selector(OnnxArcticSelector),
    Onnx(OnnxArcticMember),
}
