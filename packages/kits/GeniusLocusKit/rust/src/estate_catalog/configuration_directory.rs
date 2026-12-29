// EstateCatalog::configuration_directory and its per-thread test seam.

use std::cell::RefCell;
use std::path::PathBuf;

use moot_product_identity::storage as identity;

use super::EstateCatalog;

/// A thread's own setting of the configuration-directory test seam.
#[derive(Debug, Clone)]
enum ThreadOverride {
    /// This thread never called the setter: a worker thread a test spawned,
    /// or any production thread. It reads the process-wide fallback.
    Untouched,
    /// This thread pointed the catalog at a scratch directory.
    Set(PathBuf),
    /// This thread set an override and then restored the platform directory.
    Cleared,
}

thread_local! {
    /// Test seam only: redirects the configuration directory for the thread
    /// that set it. Per thread so tests, which the harness runs on separate
    /// threads, each redirect the catalog in parallel without seeing each
    /// other's directory. Production code never sets it.
    static CONFIGURATION_DIRECTORY_OVERRIDE: RefCell<ThreadOverride> = const { RefCell::new(ThreadOverride::Untouched) };
}

/// Test seam only: the most recent directory any thread set, read by a
/// thread that never set one itself. Without it, code under test that reads
/// the catalog on a worker thread (a tokio worker, a spawned thread) would
/// reach the developer's real catalog. Clearing an override never empties
/// it, for the same reason: a worker of a test that is still running must
/// not fall through to the real directory. It may name another test's
/// scratch directory, never the real one. Stays `None` in production, where
/// nothing sets the seam, so every thread reads the platform directory.
static CONFIGURATION_DIRECTORY_FALLBACK: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

impl EstateCatalog {
    /// The configuration directory: where `estatecatalog.json` lives, fixed
    /// for the life of the install (`moot_product_identity::storage::
    /// configuration_directory`). Tests redirect it through
    /// `set_configuration_directory_override`; nothing else can. A thread
    /// that set an override reads its own; a thread that never set one reads
    /// the most recent override any thread set, else the platform directory.
    pub fn configuration_directory() -> PathBuf {
        match CONFIGURATION_DIRECTORY_OVERRIDE.with(|cell| cell.borrow().clone()) {
            ThreadOverride::Set(dir) => dir,
            ThreadOverride::Cleared => identity::configuration_directory(),
            ThreadOverride::Untouched => CONFIGURATION_DIRECTORY_FALLBACK
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .clone()
                .unwrap_or_else(identity::configuration_directory),
        }
    }

    /// Test seam: point the configuration directory at a scratch directory
    /// for the calling thread (`None` restores the product identity's for
    /// that thread). Threads that each set one run in parallel without a
    /// lock and never see each other's. A `Some` also becomes the
    /// process-wide fallback, so code under test that reads the catalog on a
    /// thread that never set the seam (a worker it spawns) reads a scratch
    /// directory, never the real catalog. Compiled only for this crate's
    /// tests and for builds that enable the `test-seams` feature.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn set_configuration_directory_override(dir: Option<PathBuf>) {
        if let Some(dir) = &dir {
            *CONFIGURATION_DIRECTORY_FALLBACK
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(dir.clone());
        }
        let setting = dir.map_or(ThreadOverride::Cleared, ThreadOverride::Set);
        CONFIGURATION_DIRECTORY_OVERRIDE.with(|cell| *cell.borrow_mut() = setting);
    }
}
