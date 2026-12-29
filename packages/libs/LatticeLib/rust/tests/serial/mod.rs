//! Coordination for the live word-class table/version and shared novel-token cache.
//! Table swappers and cache-count comparisons need exclusive access. Recorders and
//! live-table readers share access; tests using only local values need no guard.
//! The deliberate-panic guard test poisons GLOBAL_LOCK for the rest of the run, so
//! take the lock only through these functions, which recover from poison.

use lattice_lib::novel_token_cache::HMM_VITERBI_VERSION;
use lattice_lib::word_class_table::bundled_table_version;
use lattice_lib::{
    default_pool_dir, default_submitter, default_table_artifact, global_table, swap_global_table,
    NovelTokenCache, WordClassTableCache, SHARED_NOVEL_CACHE,
};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Once, OnceLock, RwLock, RwLockReadGuard, RwLockWriteGuard};

static GLOBAL_LOCK: RwLock<()> = RwLock::new(());
static INITIALIZE_RUNTIME: Once = Once::new();
// The pool root this process created. The exit hook removes this path and nothing
// else, never an inherited LATTICE_POOL_DIR value or another run's directory.
static OWNED_POOL_ROOT: OnceLock<PathBuf> = OnceLock::new();

unsafe extern "C" {
    // The C runtime's exit hook. std links the C runtime on every target this crate
    // builds for, so declaring it here needs no crate dependency.
    fn atexit(callback: extern "C" fn()) -> std::ffi::c_int;
}

// Runs inside exit(), after the harness has finished every test, so no test can
// still write into the pool. It must not panic: a panic cannot unwind out of an
// `extern "C"` function and aborts the process instead.
extern "C" fn remove_owned_pool_root() {
    if let Some(root) = OWNED_POOL_ROOT.get() {
        let _ = std::fs::remove_dir_all(root);
    }
}

// Pin the process-wide pool before seeding the table/cache, so tests never
// reconcile a developer artifact and the real submitter stays in this temp pool.
// The override stays set for the whole process: the cached submitter captures
// this path, and a later BUNDLE seed must land here too. The environment ends
// with the process; the exit hook removes the directory.
fn initialize_runtime() {
    INITIALIZE_RUNTIME.call_once(|| {
        // Register first: the hook does nothing until a root is recorded below.
        // SAFETY: atexit only stores the function pointer. The callback takes no
        // arguments, removes only the path in OWNED_POOL_ROOT and never unwinds.
        let registered = unsafe { atexit(remove_owned_pool_root) };
        assert_eq!(registered, 0, "register the integration pool cleanup at exit");
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("test clock must be after the epoch")
            .as_nanos();
        let parent = Path::new(env!("CARGO_TARGET_TMPDIR"));
        std::fs::create_dir_all(parent).expect("create the Cargo test temp directory");
        let root = parent.join(format!(
            "lattice_integration_pool_{}_{}",
            std::process::id(),
            nonce
        ));
        // create_dir fails on an existing path, so the recorded root is always a
        // directory this process created.
        std::fs::create_dir(&root).expect("create isolated integration pool root");
        OWNED_POOL_ROOT
            .set(root.clone())
            .expect("the integration pool root is recorded once");
        let pool_dir = root.join("pool");
        std::fs::create_dir(&pool_dir).expect("create isolated integration pool");
        std::env::set_var("LATTICE_POOL_DIR", &pool_dir);
        lattice_lib::seed_global_table(
            &default_table_artifact(),
            &default_pool_dir().join("quarantine"),
        );
        // Mirror init_shared_cache's configured-pool branch: the pool is pinned
        // above. Lock-only tests must not pay for an FDC bundle build here.
        SHARED_NOVEL_CACHE.get_or_init(|| {
            NovelTokenCache::new(
                bundled_table_version(),
                "other",
                HMM_VITERBI_VERSION,
                default_submitter(std::time::SystemTime::now),
            )
        });
    });
}

/// Hold while recording tokens or reading the live table. The lock is recovered after a panic.
pub fn shared_lock() -> RwLockReadGuard<'static, ()> {
    // Seed the isolated table/cache without building BUNDLE before sharing access.
    initialize_runtime();
    GLOBAL_LOCK
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Exclusive access that restores the entry table by content on drop, including after a panic.
pub struct ExclusiveGuard {
    entry: Arc<WordClassTableCache>,
    // Keep the write lock until after Drop restores the entry table.
    _lock: RwLockWriteGuard<'static, ()>,
}

impl Drop for ExclusiveGuard {
    fn drop(&mut self) {
        if !Arc::ptr_eq(&global_table(), &self.entry) {
            swap_global_table((*self.entry).clone());
        }
    }
}

/// Hold while swapping the live table or comparing cache counts. The lock is recovered after a panic.
/// The guard restores the table found on entry when it drops, including when the test panics.
/// If the table changed, restoration publishes a fresh snapshot of its entry content with a version bump.
pub fn exclusive_lock() -> ExclusiveGuard {
    // Seed the isolated table/cache, not BUNDLE, before taking exclusive access.
    initialize_runtime();
    let lock = GLOBAL_LOCK
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let entry = global_table();
    ExclusiveGuard { entry, _lock: lock }
}
