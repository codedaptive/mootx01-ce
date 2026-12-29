use crate::drawer_fingerprint::EstateFingerprintFamilies;
use crate::node_bundle_store::NodeBundleStore;
use substrate_kernel::kernel::SubstrateKernel;

/// Recomputes Bundle A from a node's active drawer set.
///
/// Borrowed dependencies (the bundle store and the fingerprint
/// families) live in the caller's context; the materializer holds
/// references so a Dreaming tick can construct a fresh materializer
/// per pass without ownership churn. The kernel is held by value so
/// callers can swap in a SIMD backend without rebuilding the
/// materializer.
pub struct BundleMaterializer<'a, K: SubstrateKernel> {
    pub(super) bundles: &'a NodeBundleStore,
    pub(super) families: &'a EstateFingerprintFamilies,
    pub(super) kernel: K,
}
