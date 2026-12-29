/// One worker loop's body: one bounded claim per call. `Continue` keeps the
/// loop going; `Break` ends it, which a body returns when its estate is no
/// longer open (closed, never opened or mid-close).
pub(super) type WorkerBody = Box<dyn FnMut() -> std::ops::ControlFlow<()> + Send + 'static>;
