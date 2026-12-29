use std::path::PathBuf;
use std::sync::Mutex;

/// The process-wide state, behind one mutex.
///
/// - `configured`: the most recent path the application named.
/// - `loaded`: the canonical path of the runtime, set once by a successful load.
/// - `refused`: the canonical path of the first library a load refused, set once
///   and kept for the process. `ort`'s `init_from` keeps the first path it is
///   given (the `G_ORT_DYLIB_PATH` once-only cell in ort 2.0.0-rc.10). A later
///   request for another path would make `ort` retry that first path while this
///   lib reported the second, so the refusal is remembered and later requests
///   that pass the path checks report the first path instead.
#[derive(Default)]
pub(crate) struct RuntimeState {
    pub(crate) configured: Option<PathBuf>,
    pub(crate) loaded: Option<PathBuf>,
    pub(crate) refused: Option<PathBuf>,
}

// Every lock of `STATE`, in this crate's production functions and in its unit test,
// recovers a poisoned lock with `into_inner` and keeps the recorded state as
// it stands. That recovery does not clear the poison flag, reset `ort`, or repair
// any inconsistency a panic left behind. The only panic this crate catches is
// `ort`'s loader, and that catch sits inside `initialize`'s guard: the unwind stops
// inside the guard, so the guard is not dropped while panicking and the caught
// panic does not poison `STATE`.
pub(crate) static STATE: Mutex<RuntimeState> = Mutex::new(RuntimeState { configured: None, loaded: None, refused: None });
