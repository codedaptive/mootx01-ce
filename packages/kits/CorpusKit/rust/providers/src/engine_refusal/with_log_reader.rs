//! `with_log_reader`.

use super::log_reader::{LogReader, SCRIPTED};

/// Run `f` with `reader` as this thread's log; the slot is cleared even when
/// `f` panics. A test seam, for this module's and `onnx_graph_set`'s unit tests
/// and the integration program's engine-rule test; built only for tests and
/// with `test-seams`, so it is absent from the shipped build.
#[cfg(any(test, feature = "test-seams"))]
pub fn with_log_reader<R>(reader: Box<LogReader>, f: impl FnOnce() -> R) -> R {
    struct Clear;
    impl Drop for Clear { fn drop(&mut self) { SCRIPTED.with(|slot| *slot.borrow_mut() = None); } }
    SCRIPTED.with(|slot| *slot.borrow_mut() = Some(reader));
    let _clear = Clear;
    f()
}
