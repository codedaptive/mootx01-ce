//! `selected_library_digest`: the library digest in a selected-Tiny adapter version.
use model_runtime_kit::RuntimeFailure;

/// The selector package's template-library digest carried in a selected-Tiny
/// adapter version (`arctic-selected-tiny-v2:<digest>`); `UnsupportedPackage`
/// when the prefix is not that or the digest is empty. The digest rides in the
/// recipe (`selected_recipe`), because a recipe change invalidates completion
/// receipts without changing the model weights, and in the package's adapter
/// version, which this parses it back from.
pub fn selected_library_digest(adapter: &str) -> Result<&str, RuntimeFailure> {
    adapter.strip_prefix("arctic-selected-tiny-v2:")
        .filter(|digest| !digest.is_empty())
        .ok_or(RuntimeFailure::UnsupportedPackage)
}
