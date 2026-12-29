//! The test-only seam that replaces the recorded SQLite initialization result.

/// Test-only seam whose initialiser runs on the first result read and is cached thereafter.
/// Installing it affects only the calling thread, not spawned threads. The initialiser
/// runs under the mutex, so it must not open a connection through the same seam.
#[cfg(any(test, feature = "test-init-seam"))]
pub struct SqliteInitializeOverride {
    initialiser: Box<dyn Fn() -> i32 + Send + Sync>,
    state: std::sync::Mutex<(Option<i32>, usize)>,
}

#[cfg(any(test, feature = "test-init-seam"))]
impl SqliteInitializeOverride {
    /// Creates a seam that records `initialiser`'s result at most once, on first read.
    /// The initialiser runs under the mutex and must not open through this seam.
    pub fn new(initialiser: impl Fn() -> i32 + Send + Sync + 'static) -> Self {
        Self {
            initialiser: Box::new(initialiser),
            state: std::sync::Mutex::new((None, 0)),
        }
    }

    /// Returns the cached result, running the initialiser only on the first read.
    /// It runs under the mutex and must not open through this seam.
    pub fn result(&self) -> i32 {
        let mut state = self.state.lock().unwrap();
        if let Some(result) = state.0 {
            return result;
        }
        let result = (self.initialiser)();
        state.0 = Some(result);
        state.1 += 1;
        result
    }

    /// How many times the initialiser has run: zero before the first result read, one after.
    pub fn initialiser_runs(&self) -> usize {
        self.state.lock().unwrap().1
    }
}

#[cfg(any(test, feature = "test-init-seam"))]
thread_local! {
    /// Replaces the refusal decision only; the live recorded result is still read first.
    pub(crate) static SQLITE_INITIALIZE_OVERRIDE:
        std::cell::RefCell<Option<std::sync::Arc<SqliteInitializeOverride>>> =
        const { std::cell::RefCell::new(None) };
}
