use super::BundleMaterializer;
use crate::drawer::Drawer;
use crate::drawer_fingerprint::EstateFingerprintFamilies;
use crate::error::LocusKitError;
use crate::node_bundle_store::{BundleKind, NodeBundleStore};
use substrate_kernel::kernel::SubstrateKernel;
use substrate_types::count_vector::CountVector256;

impl<'a, K: SubstrateKernel> BundleMaterializer<'a, K> {
    /// Build a materializer over an existing bundle store and the
    /// estate's hyperplane families.
    pub fn new(
        bundles: &'a NodeBundleStore,
        families: &'a EstateFingerprintFamilies,
        kernel: K,
    ) -> Self {
        BundleMaterializer {
            bundles,
            families,
            kernel,
        }
    }

    /// Recompute Bundle A for one room: fold the supplied active
    /// drawer set into a count-vector and store it. Returns the
    /// resulting count-vector so callers can pipe it forward (e.g.
    /// into a roll-up) without a round-trip read.
    ///
    /// Bundle A is the "active centroid" per cookbook §11.5: a fold over the
    /// room's Cluster A drawers (Active, Pending, Contested, Accepted). Callers
    /// MUST filter to `State::is_cluster_a` before passing `active_drawers`. The
    /// fetch returns ALL non-tombstoned rows, including
    /// Superseded/Withdrawn/Decayed/Expired/Rejected, and feeding those in folds
    /// the wrong population into the active centroid. This method does not
    /// filter; the caller owns the filter.
    pub fn materialize_room(
        &self,
        wing: &str,
        room: &str,
        active_drawers: &[&Drawer],
        now: i64,
    ) -> Result<CountVector256, LocusKitError> {
        let fingerprints: Vec<_> = active_drawers
            .iter()
            .map(|d| self.families.fingerprint(d))
            .collect();
        let cv = self.kernel.count_fold_256(&fingerprints);
        self.bundles
            .put(wing, room, BundleKind::ActiveA, &cv, now)?;
        Ok(cv)
    }

    /// Roll Bundle A up to the wing by merging its already-
    /// materialized room bundles. By the count-vector's associativity
    /// this equals the direct fold of every active drawer in the wing,
    /// so callers may materialize rooms in any order and roll up
    /// afterward. Returns the wing-level count-vector.
    pub fn roll_up_wing(&self, wing: &str, now: i64) -> Result<CountVector256, LocusKitError> {
        let rooms = self.bundles.rooms(wing, BundleKind::ActiveA)?;
        let mut acc = CountVector256::zero();
        for entry in &rooms {
            acc.merge(&entry.bundle);
        }
        self.bundles.put(
            wing,
            NodeBundleStore::WING_ROLLUP_ROOM,
            BundleKind::ActiveA,
            &acc,
            now,
        )?;
        Ok(acc)
    }
}
