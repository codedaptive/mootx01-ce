// codechi:test zut
use super::*;
use std::cell::RefCell;

#[test]
fn records_the_onnx_runtime_path_before_serving_and_returns_the_answer() {
    let log = RefCell::new(Vec::new());
    let answer = record_onnx_runtime_then_serve(
        |path| log.borrow_mut().push(if path.is_none() { "configure:none" } else { "configure:some" }),
        || {
            log.borrow_mut().push("serve");
            42
        },
    );
    assert_eq!(*log.borrow(), ["configure:none", "serve"]);
    assert_eq!(answer, 42);
}
