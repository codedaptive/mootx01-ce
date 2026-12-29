//! One `VectorStore` per storage instance.
//!
//! A `VectorStore` keeps per-instance in-memory state over its storage: the
//! generation caches, the open-publish flip guard (`registry_flips_open` /
//! `registry_flip_epoch`, see `RegistryFlipWindow`), and the binary, float
//! and HNSW indexes. A second store over the same storage cannot see the
//! first one's open flip, so it could cache a serving generation that has not
//! committed. `VectorStore::shared_for` therefore hands every caller with the
//! same storage instance the same store.
//!
//! Identity, not equality: the key is the address of the storage object
//! behind the `Arc<dyn Storage>` (the data half of the fat pointer). Two
//! `Arc`s cloned from one storage share the key; two storages configured
//! identically do not.
//!
//! Lifetime: the registry holds a `Weak<VectorStore>` only. It keeps neither
//! the store nor (through the store's own `Arc`) the storage alive, so a
//! closed estate frees its store. A key can only be reused by a new storage
//! after the old storage is freed, and the old storage is only freed after
//! its store is, so a live `Weak` always belongs to the storage at that
//! address. Dead entries are swept on every call, which bounds the map by
//! the number of live stores.
//!
//! Sidecar comparison: two sidecar paths name the same sidecar when their
//! lexically normalised absolute paths are equal (`sidecar_identity`). The
//! Swift port applies the same rule, so the two ports accept and refuse the
//! same pairs.

use super::*;
use std::collections::HashMap;
use std::path::{Component, Path};
use std::sync::{OnceLock, Weak};

mod shared_for;

/// One registry entry: the store and the sidecar it was opened with, which a
/// later opener's sidecar is compared against through `sidecar_identity`.
struct SharedEntry {
    store: Weak<VectorStore>,
    sidecar_path: Option<PathBuf>,
}

/// Process-wide map from storage address to its store. The mutex is held
/// across the look-up-or-create, so concurrent openers on one storage
/// construct exactly one store.
fn shared_registry() -> &'static Mutex<HashMap<usize, SharedEntry>> {
    static REGISTRY: OnceLock<Mutex<HashMap<usize, SharedEntry>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

/// The identity key of a storage: the address of the object the `Arc`
/// points at. The cast to a thin pointer drops the vtable half, which can
/// differ between two `Arc<dyn Storage>` of one object across codegen units.
fn storage_key(storage: &Arc<dyn Storage>) -> usize {
    Arc::as_ptr(storage) as *const () as usize
}

/// The identity of a sidecar for the registry's comparison: the absolute path
/// (a relative path resolves against the current directory), with `.`
/// components dropped and each `..` removing the component before it (a `..`
/// at the root stays at the root). Purely lexical: symlinks are not resolved
/// and the filesystem is not read. A trailing `/` and repeated `/` do not
/// change the identity. Twin: `sidecarIdentity` in
/// Sources/SynapseKit/VectorStore+SharedRegistry.swift.
///
/// `std::path::absolute` is not used because the crate's minimum Rust
/// version predates it; joining onto the current directory is the same step.
fn sidecar_identity(path: Option<&Path>) -> Option<PathBuf> {
    let path = path?;
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        // Without a readable current directory the relative path is folded
        // as given; it then cannot equal any absolute path.
        std::env::current_dir().map(|dir| dir.join(path)).unwrap_or_else(|_| path.to_path_buf())
    };
    let mut normalised = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::CurDir => {}
            // `pop` on the bare root returns false and leaves the root.
            Component::ParentDir => {
                normalised.pop();
            }
            other => normalised.push(other.as_os_str()),
        }
    }
    Some(normalised)
}
