//! The estate tree under test: the planted orphan, and the snapshots of the
//! estate directory and key backup folder that must not change.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::scratch::Scratch;

/// The catalog's default estate name. `install` and a bare `serve` both read it as
/// the active estate.
pub(super) const DEFAULT_ESTATE: &str = "default";

/// The estate database file at the canonical estate path.
pub(super) const ESTATE_DATABASE: &str = "estate.sqlite";

/// The estate manifest, which records the estate's encryption posture.
const ESTATE_MANIFEST: &str = "estate.json";

/// The estate key file written beside an encrypted estate.
const KEY_FILE: &str = "db.key";

/// The suffix the aside copy carries: the canonical file name with this appended.
const ASIDE_SUFFIX: &str = ".pre-encryption";

/// Stands in for the plaintext copy an interrupted encryption leaves. Any bytes do:
/// the guard looks at the name and never reads the content.
const ORPHAN_BYTES: &[u8] = b"SQLite format 3\0orphaned pre-encryption copy\n";

/// One entry under a watched directory. A link is recorded by its target and never
/// followed, so the snapshot cannot reach outside the tree it was taken of.
#[derive(Debug, PartialEq, Eq)]
enum Entry {
    Directory,
    File(Vec<u8>),
    Link(PathBuf),
}

/// Every entry under a directory, keyed by its path relative to that directory.
type Tree = BTreeMap<PathBuf, Entry>;

/// Plants the orphan in `estate`: the aside copy, with no file at the canonical path.
/// Returns the aside path the refusal must name.
pub(super) fn plant_orphan(estate: &Path) -> PathBuf {
    std::fs::create_dir_all(estate).expect("setup: create the estate directory");
    let aside = aside_path(estate);
    std::fs::write(&aside, ORPHAN_BYTES).expect("setup: write the aside copy");
    assert!(
        !entry_exists(&estate.join(ESTATE_DATABASE)),
        "setup: the canonical estate file must be absent"
    );
    assert!(entry_exists(&aside), "setup: the aside copy must be present");
    aside
}

/// The aside path for `estate`: the canonical estate file name with the suffix
/// appended. Matches the guard's sibling rule (`path` plus `.pre-encryption`).
pub(super) fn aside_path(estate: &Path) -> PathBuf {
    let mut name = estate.join(ESTATE_DATABASE).into_os_string();
    name.push(ASIDE_SUFFIX);
    PathBuf::from(name)
}

/// Whether anything is at `path`, a dangling link included. `exists()` would follow
/// links and miss one.
pub(super) fn entry_exists(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

/// Every entry under `root`, recursively. An absent root holds nothing.
fn snapshot(root: &Path) -> Tree {
    let mut tree = Tree::new();
    collect(root, Path::new(""), &mut tree);
    tree
}

fn collect(root: &Path, relative: &Path, tree: &mut Tree) {
    let Ok(entries) = std::fs::read_dir(root.join(relative)) else {
        return;
    };
    for entry in entries.map_while(Result::ok) {
        let key = relative.join(entry.file_name());
        let path = entry.path();
        let meta = std::fs::symlink_metadata(&path).expect("snapshot: stat entry");
        if meta.file_type().is_symlink() {
            let target = std::fs::read_link(&path).expect("snapshot: read link");
            tree.insert(key, Entry::Link(target));
        } else if meta.is_dir() {
            tree.insert(key.clone(), Entry::Directory);
            collect(root, &key, tree);
        } else {
            let bytes = std::fs::read(&path).expect("snapshot: read file");
            tree.insert(key, Entry::File(bytes));
        }
    }
}

/// The state the refusal contract protects: the estate directory and the key backup
/// folder, each as a snapshot taken before the run.
pub(super) struct Watched {
    estate: Tree,
    backup: Tree,
}

impl Watched {
    pub(super) fn take(scratch: &Scratch, estate: &Path) -> Self {
        Watched { estate: snapshot(estate), backup: snapshot(&scratch.key_backup()) }
    }

    /// Asserts that nothing was created or modified since `self` was taken. The named
    /// checks come first so a failure says what was created; the snapshot comparison
    /// then catches any other change, including a modified manifest or a file the
    /// guard would have left behind.
    pub(super) fn assert_unchanged(&self, entry: &str, scratch: &Scratch, estate: &Path) {
        assert!(
            !entry_exists(&estate.join(ESTATE_DATABASE)),
            "{entry} created the canonical estate file {ESTATE_DATABASE}"
        );
        assert!(
            !entry_exists(&estate.join(ESTATE_MANIFEST)),
            "{entry} created the estate manifest {ESTATE_MANIFEST}"
        );
        assert!(
            !entry_exists(&estate.join(KEY_FILE)),
            "{entry} created the estate key file {KEY_FILE}"
        );
        self.assert_snapshots_unchanged(entry, scratch, estate);
    }

    /// Asserts that the estate directory and the key backup folder match their snapshots.
    /// The mount test uses this alone: its estate keeps the manifest that `db create`
    /// wrote, so the absence checks in `assert_unchanged` do not apply to it.
    pub(super) fn assert_snapshots_unchanged(&self, entry: &str, scratch: &Scratch, estate: &Path) {
        let after = Watched::take(scratch, estate);
        assert_eq!(after.backup, self.backup, "{entry} changed the key backup folder");
        assert_eq!(after.estate, self.estate, "{entry} changed the estate directory");
    }
}
