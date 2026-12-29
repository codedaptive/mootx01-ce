// fdc_runtime.rs — Runtime FDC entry point
//
// Loads the bundled pinned artifacts (Lexicon.json, FDCFrame.json,
// FDCSignatures.json) once per process via `include_bytes!` and exposes
// `Fdc::encode(text) -> Option<String>`. The live word-class table is seeded
// from the reconciled writable artifact with bundled bytes as fallback.
// Compact v2 signatures retain code-owned label, alias, title, and article
// terms separately from inherited ancestor terms. Classifier v4 fuses that
// hierarchy-first policy with portable integer semantic evidence.
//
// `include_bytes!` pins the embedded bytes without runtime reads; writable
// word-class artifact loading and reconciliation perform filesystem I/O.
//
// Artifact paths are relative to this source file (include_bytes! resolves
// relative to the source file, not the crate root):
//   ../../Sources/LatticeLib/Resources/{Lexicon,FDCFrame,FDCSignatures,WordClassTable}.json

//
// FILE SIZE: over 150 lines only because of the inline tests.

use std::sync::Arc;
use std::sync::OnceLock;
use crate::fdc_frame::FdcFrame;
use crate::fdc_matcher::{FdcMatcher, ScoreMode};
use crate::fdc_semantic_ranker::FdcSemanticRanker;
use crate::fdc_signatures::FdcSignatures;
use crate::lexicon::CanonicalizationLexicon;
use crate::novel_pool_submitter::{default_pool_dir, default_table_artifact};
use crate::novel_token_cache::init_shared_cache;
use crate::word_class_table;

mod fdc;
mod fdc_content_kind;
mod fdc_impl;

pub use fdc::Fdc;
pub use fdc_content_kind::FdcContentKind;

// Pinned descent cutoff (cookbook §6.1). 1 = any overlap continues descent.
// A sweep of the cutoff over 1...200 produced identical results: the frame is
// shallow, so descent rarely fires and the cutoff has little effect. `1` is
// the pinned ship value; classification accuracy is governed by within-region
// scoring (§5), not this cutoff.
pub(crate) const STOP_THRESHOLD: usize = 1;
const CLASSIFIER_VERSION: &str = "4.2.0";

/// The bundled artifacts and the assembled matcher — loaded once per process.
struct Bundle {
    matcher: FdcMatcher,
    semantic_ranker: Arc<FdcSemanticRanker>,
    version: String,
    lexicon_version: String,
    // Retained for label lookups. FdcFrame derives Clone so we clone before moving
    // into FdcMatcher, which takes ownership.
    frame: FdcFrame,
}

static BUNDLE: OnceLock<Option<Bundle>> = OnceLock::new();

// Embed the JSON artifacts at compile time. Paths are relative to this source
// file. Crate-visible so the build tests in fdc_matcher consume the same bytes
// the production bundle does.
pub(crate) const LEXICON_JSON: &[u8] = include_bytes!(
    "../../Sources/LatticeLib/Resources/Lexicon.json"
);
pub(crate) const FRAME_JSON: &[u8] = include_bytes!(
    "../../Sources/LatticeLib/Resources/FDCFrame.json"
);
pub(crate) const SIGS_JSON: &[u8] = include_bytes!(
    "../../Sources/LatticeLib/Resources/FDCSignatures.json"
);
pub(crate) const SEMANTIC_METADATA_JSON: &[u8] = include_bytes!(
    "../../Sources/LatticeLib/Resources/FDCSemanticRanker.json"
);
pub(crate) const SEMANTIC_MODEL: &[u8] = include_bytes!(
    "../../Sources/LatticeLib/Resources/FDCSemanticRanker.bin"
);
/// Test-only bundled word-class bytes read by `fdc_matcher_build_tests.rs`.
#[cfg(test)]
pub(crate) const TABLE_JSON: &[u8] = include_bytes!(
    "../../Sources/LatticeLib/Resources/WordClassTable.json"
);

fn get_bundle() -> Option<&'static Bundle> {
    BUNDLE.get_or_init(|| {
        let lexicon = CanonicalizationLexicon::from_json(LEXICON_JSON)?;
        let frame = FdcFrame::from_json(FRAME_JSON)?;
        let signatures = FdcSignatures::from_json(SIGS_JSON)?;
        let semantic_ranker = Arc::new(FdcSemanticRanker::from_artifacts(
            SEMANTIC_METADATA_JSON,
            SEMANTIC_MODEL,
        )?);

        // Reconcile the writable artifact before seeding the LIVE table (S-25):
        // a different version moves to the pool's quarantine directory and is
        // replaced by bundled bytes, without its learned tokens. Same-version
        // artifacts retain their learning. Missing, malformed, or untrusted
        // relative paths fall back to the bundled seed; a reconcile error also
        // leaves that seed live. The encode path and public word_class free fn
        // share this holder with the post-reduce in-session swap.
        let artifact_path = default_table_artifact();
        word_class_table::seed_global_table(&artifact_path, &default_pool_dir().join("quarantine"));

        // Pool submissions are pinned to the bundled version, never the writable
        // artifact's version. OnceLock makes subsequent initializations no-ops.
        init_shared_cache(&word_class_table::bundled_table_version());

        let version = signatures.version.clone();
        let lexicon_version = lexicon.version.clone();
        // The runtime uses ScoreMode::Idf: IDF-weighting the overlap penalizes
        // concept terms common across many signatures and rewards distinctive
        // ones, which improved within-region code selection over raw overlap.
        // The matcher default stays Raw; the runtime opts in
        // here. The matcher reads the live global word-class table at encode
        // time and owns none.
        let matcher = FdcMatcher::new_with_mode_hierarchy_and_semantic(
            lexicon,
            frame.clone(), // The matcher owns this copy; the bundle keeps frame for label lookups.
            &signatures,
            STOP_THRESHOLD,
            ScoreMode::Idf,
            true,
            Some(Arc::clone(&semantic_ranker)),
        );

        Some(Bundle { matcher, semantic_ranker, version, lexicon_version, frame })
    }).as_ref()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::path::PathBuf;
    use std::sync::{Mutex, Once, OnceLock};

    /// Held wherever lib tests read or change `LATTICE_POOL_DIR`.
    pub(crate) static POOL_ENV_LOCK: Mutex<()> = Mutex::new(());
    static INITIALIZE_RUNTIME: Once = Once::new();
    // The pool root this process created. The exit hook removes this path and
    // nothing else, never the inherited LATTICE_POOL_DIR value restored after the seed.
    static OWNED_POOL_ROOT: OnceLock<PathBuf> = OnceLock::new();

    unsafe extern "C" {
        // The C runtime's exit hook. std links the C runtime on every target this
        // crate builds for, so declaring it here needs no crate dependency.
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

    /// Set `LATTICE_POOL_DIR` back to a value saved with `var_os`, or remove it when
    /// the saved value is `None`. Callers hold `POOL_ENV_LOCK`.
    pub(crate) fn restore_pool_env(saved: Option<OsString>) {
        match saved {
            Some(value) => std::env::set_var("LATTICE_POOL_DIR", value),
            None => std::env::remove_var("LATTICE_POOL_DIR"),
        }
    }

    // Non-empty label lookups reach BUNDLE: seed it in a temp pool under the same
    // mutex as default-path tests. BUNDLE fixes the table seed and the cached
    // submitter on first use, so the override this process started with is restored
    // only after Fdc::is_available() returns. A panic before then leaves the temp
    // override set. The exit hook removes the temp root.
    fn initialize_runtime() {
        let _env_lock = POOL_ENV_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        INITIALIZE_RUNTIME.call_once(|| {
            let incoming = std::env::var_os("LATTICE_POOL_DIR");
            // Register first: the hook does nothing until a root is recorded below.
            // SAFETY: atexit only stores the function pointer. The callback takes no
            // arguments, removes only the path in OWNED_POOL_ROOT and never unwinds.
            let registered = unsafe { atexit(remove_owned_pool_root) };
            assert_eq!(registered, 0, "register the unit-test pool cleanup at exit");
            let nonce = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("test clock must be after the epoch")
                .as_nanos();
            let parent = std::env::temp_dir();
            std::fs::create_dir_all(&parent).expect("create the system temp directory");
            let root = parent.join(format!(
                "lattice_unit_pool_{}_{}",
                std::process::id(),
                nonce
            ));
            // create_dir fails on an existing path, so the recorded root is always a
            // directory this process created.
            std::fs::create_dir(&root).expect("create isolated unit-test pool root");
            OWNED_POOL_ROOT
                .set(root.clone())
                .expect("the unit-test pool root is recorded once");
            let pool_dir = root.join("pool");
            std::fs::create_dir(&pool_dir).expect("create isolated unit-test pool");
            std::env::set_var("LATTICE_POOL_DIR", &pool_dir);
            let _ = Fdc::is_available();
            restore_pool_env(incoming);
        });
    }

    #[test]
    fn label_empty_returns_none() {
        // slow: end-to-end product validation (FDC build)
        initialize_runtime();
        // Empty string must return None regardless of artifact availability.
        assert_eq!(Fdc::label(""), None);
    }

    #[test]
    fn label_code_not_in_frame_returns_none() {
        // slow: end-to-end product validation (FDC build)
        initialize_runtime();
        if !Fdc::is_available() {
            return;
        }
        // A clearly invalid code is absent from the frame.
        assert_eq!(Fdc::label("NOTACODE"), None);
    }

    #[test]
    fn label_integer_code_returns_own_label() {
        // slow: end-to-end product validation (FDC build)
        initialize_runtime();
        if !Fdc::is_available() {
            return;
        }
        // Integer codes resolve to their OWN frame label, never an ancestor's —
        // sibling codes listed together must stay distinguishable. "006" and its
        // parent "000" carry distinct labels in the frame, so the lookups differ.
        let leaf = Fdc::label("006");
        let root = Fdc::label("000");
        assert!(leaf.is_some(), "label(\"006\") should resolve to its own frame label");
        assert!(root.is_some(), "label(\"000\") should resolve to its own frame label");
        assert_ne!(leaf, root, "label(\"006\") must be \"006\"'s own label, not the parent's");
    }

    #[test]
    fn label_decimal_code_returns_own_label() {
        // slow: end-to-end product validation (FDC build)
        initialize_runtime();
        if !Fdc::is_available() {
            return;
        }
        // A decimal code (contains '.') returns its own label, distinct from
        // its integer parent's label.
        let decimal_label = Fdc::label("006.6");
        let parent_label = Fdc::label("006");
        if decimal_label.is_some() && parent_label.is_some() {
            assert_ne!(
                decimal_label, parent_label,
                "label(\"006.6\") must return its own label, not \"006\"'s"
            );
        }
    }

    #[test]
    fn bundled_labels_have_expected_text() {
        // slow: end-to-end product validation (FDC build)
        initialize_runtime();
        assert_eq!(Fdc::label("002").as_deref(), Some("History of the book"));
        assert_eq!(Fdc::label("004").as_deref(), Some("Computers + Computer science"));
        assert_eq!(Fdc::label("615.88").as_deref(), Some("Patent medicines"));
        assert_eq!(Fdc::label("615.89").as_deref(), Some("Traditional medicine"));
        assert_eq!(Fdc::label("971.4").as_deref(), Some("Quebec (Province)"));
    }
}
