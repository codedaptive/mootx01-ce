// codechi:test zut
use std::time::Duration;
use crate::onnx_call_bounds::OnnxCallBounds;

#[test]
fn deadline_contract_live_bounds() {
    assert_eq!(OnnxCallBounds::live().run, Duration::from_secs(30));
}
