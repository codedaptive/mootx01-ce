//! The scratch tree, the staged settings and encoder directory, and the estate the backfill opens.

use std::path::{Path, PathBuf};

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::EstateCatalog;
use serde_json::json;
use tempfile::TempDir;

/// The encoder model the seeded registry row names. Its directory is staged at
/// `<configuration directory>/models/<MODEL_ID>`.
const MODEL_ID: &str = "arctic-embed-s-w60";

/// The graph artifact `artifact_name_for(MODEL_ID)` yields. The graphs sit in
/// `<model directory>/<GRAPH_ARTIFACT>/`.
const GRAPH_ARTIFACT: &str = "ArcticEmbedS";

/// One fixed-shape graph, named `<artifact>-r<rows>_l<length>.onnx`. The shape ladder is read
/// from its name; the file is never opened before the owner is called.
const GRAPH_FILE: &str = "ArcticEmbedS-r1_l128.onnx";

/// The weights beside the graphs. Only its presence is checked before the owner is called.
const WEIGHTS_FILE: &str = "ArcticEmbedS.weights";

/// The vocabulary the factory checks. Its sha256 equals `EncoderModelSeed::TOKENIZER_HASH`.
const VOCABULARY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/encoder-models/vocab/vocab.txt");

/// The settings file at the root of the configuration directory.
const SETTINGS_FILE: &str = "config.json";

/// The library the settings name. It is never created, so the owner must refuse it as missing.
const LIBRARY_FILE: &str = "libonnxruntime.dylib";

/// The estate directory name given to `--db`. The transient estate takes it as its name.
const ESTATE_NAME: &str = "onnx-load";

/// The estate database file inside the estate directory.
const ESTATE_DATABASE: &str = "estate.sqlite";

/// The owner the maintenance open records. `commands/upgrade/maintenance_registry.rs` passes the same value.
const ESTATE_OWNER: &str = "aria-mcp-default";

/// A fresh scratch tree for one test. `home` is HOME and `data` is XDG_DATA_HOME, so the
/// configuration directory is `<data>/mootx01`.
pub(super) struct Scratch {
    _tree: TempDir,
    /// Canonical, so the path the binary prints is spelled the way the test builds it.
    pub(super) root: PathBuf,
    pub(super) home: PathBuf,
    pub(super) data: PathBuf,
}

impl Scratch {
    pub(super) fn new() -> Self {
        let tree = TempDir::new().expect("create scratch directory");
        let root = std::fs::canonicalize(tree.path()).expect("canonicalize scratch directory");
        let home = root.join("home");
        let data = root.join("data");
        std::fs::create_dir_all(&home).expect("create scratch HOME");
        std::fs::create_dir_all(&data).expect("create scratch XDG_DATA_HOME");
        Scratch { _tree: tree, root, home, data }
    }

    /// The configuration directory the binary resolves: `<data>/mootx01`.
    fn configuration(&self) -> PathBuf {
        self.data.join("mootx01")
    }

    /// The absolute library path the settings name. It is never created.
    pub(super) fn library(&self) -> PathBuf {
        self.root.join("ort").join(LIBRARY_FILE)
    }
}

/// Writes the settings file that names the library, and stages the encoder directory so the
/// span-encode step reaches the owner. The placeholders are checked for existence only.
pub(super) fn stage(scratch: &Scratch) {
    let configuration = scratch.configuration();
    std::fs::create_dir_all(&configuration).expect("create configuration directory");
    let settings = json!({
        "recall_compression": {
            "enabled": false,
            "ort_library": scratch.library().display().to_string(),
        }
    });
    std::fs::write(configuration.join(SETTINGS_FILE), settings.to_string()).expect("write config.json");

    let model = configuration.join("models").join(MODEL_ID);
    let graphs = model.join(GRAPH_ARTIFACT);
    std::fs::create_dir_all(&graphs).expect("create model directory");
    for file in ["config.json", "tokenizer.json", "model.safetensors"] {
        std::fs::write(model.join(file), b"placeholder").expect("write model placeholder");
    }
    std::fs::copy(VOCABULARY, model.join("vocab.txt")).expect("copy vocab.txt from tools/encoder-models");
    std::fs::write(graphs.join(GRAPH_FILE), b"placeholder").expect("write graph placeholder");
    std::fs::write(graphs.join(WEIGHTS_FILE), b"placeholder").expect("write weights placeholder");
}

/// Points the catalog's configuration directory at a scratch directory for the calling thread,
/// and makes it the process-wide fallback for threads that never set one. Dropping it restores
/// the product directory for the calling thread only; the process-wide fallback keeps the scratch
/// directory.
struct ConfigurationOverride;

impl ConfigurationOverride {
    fn install(directory: &Path) -> Self {
        EstateCatalog::set_configuration_directory_override(Some(directory.to_path_buf()));
        ConfigurationOverride
    }
}

impl Drop for ConfigurationOverride {
    fn drop(&mut self) {
        EstateCatalog::set_configuration_directory_override(None);
    }
}

/// Creates a current-format estate at `<dir>/<ESTATE_NAME>/estate.sqlite` through the same
/// maintenance open `upgrade` uses, and returns the estate directory, the `--db` value. The
/// registry is dropped before the run, so the file is closed.
///
/// The open runs in this process, where HOME is the developer's. It reads the configuration
/// directory for the identity folder and the model directory, so the directory is pointed at the
/// scratch configuration directory, the one the binary resolves, for the length of the open.
pub(super) fn create_estate(scratch: &Scratch) -> PathBuf {
    let directory = scratch.root.join("transient").join(ESTATE_NAME);
    std::fs::create_dir_all(&directory).expect("create estate directory");
    let database = directory.join(ESTATE_DATABASE);
    let _configuration_guard = crate::serial::lock_configuration();
    let _configuration = ConfigurationOverride::install(&scratch.configuration());
    let registry = EstateRegistry::new_sqlite_for_maintenance_with_report_at(
        &database.display().to_string(), ESTATE_OWNER, 1_700_000_000_123,
    )
        .expect("maintenance open creates a current estate").0;
    drop(registry);
    directory
}
