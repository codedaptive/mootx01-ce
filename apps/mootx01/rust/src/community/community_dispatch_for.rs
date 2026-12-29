//! `community_dispatch_for`: the community dispatch over the estate the serve
//! has already opened.
//!
//! No test file of its own: it needs a real opened estate, which is an
//! integration test.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use super::community_provider_state_for::community_provider_state_for;
use super::contract::CommunityDispatch;
use super::estate_lifecycle::EstateLifecycleCoordinator;
use super::glk_estate_opener::GlkEstateOpener;
use super::glk_review_estate::GlkReviewEstate;
use super::glk_transfer_estate::GlkTransferEstate;
use super::lan::CommunityLanCoordinator;
use super::review::CommunityReviewCoordinator;
use super::served_estate::ServedEstate;
use super::transfer::{CommunityTransferCoordinator, ThreadJobRunner};

/// The identity, estate-lifecycle, review, transfer and LAN tools over
/// `served`, and with `vault-resident-hook` the Obsidian tools. The
/// lifecycle, review, transfer and Obsidian coordinators keep their sidecars
/// in `layout_dir`, which must already exist
/// (`EstateLifecycleCoordinator::new` requires it), and the LAN coordinator
/// counts the capture ledger there. The review and Obsidian coordinators read
/// the system time in epoch milliseconds; the transfer coordinator reads it
/// once per call and passes that instant to the transfer estate. The transfer
/// jobs run on `ThreadJobRunner`. The transfer
/// and LAN coordinators are always set, as Swift's daemon sets its own; the
/// Obsidian coordinator is set only in a build with `vault-resident-hook`.
pub fn community_dispatch_for(served: ServedEstate, layout_dir: PathBuf) -> CommunityDispatch {
    let lifecycle =
        EstateLifecycleCoordinator::new(Arc::new(GlkEstateOpener::new(served.clone(), Arc::new(epoch_ms))), layout_dir.clone());
    let review = CommunityReviewCoordinator::new(
        Arc::new(GlkReviewEstate::new(served.clone())),
        layout_dir.clone(),
        Arc::new(epoch_ms),
    );
    let transfer = CommunityTransferCoordinator::new(
        Arc::new(GlkTransferEstate::new(served.clone())),
        Arc::new(ThreadJobRunner),
        layout_dir.clone(),
        Arc::new(epoch_ms),
    );
    let dispatch = CommunityDispatch::new(community_provider_state_for(&served.handle), Some(Arc::new(lifecycle)))
        .with_review(Arc::new(review))
        .with_transfer(Arc::new(transfer))
        .with_lan(Arc::new(CommunityLanCoordinator::new(layout_dir.clone())));
    #[cfg(feature = "vault-resident-hook")]
    let dispatch = dispatch.with_obsidian(obsidian_for(served, layout_dir));
    dispatch
}

/// The Obsidian coordinator over VaultKit's resident service on `served`,
/// checking the vault folder every 30 s while it syncs (Swift's default), and
/// resumed once if the sync was left enabled.
#[cfg(feature = "vault-resident-hook")]
fn obsidian_for(served: ServedEstate, layout_dir: PathBuf) -> Arc<super::obsidian::CommunityObsidianCoordinator> {
    let estate_id = uuid::Uuid::from_bytes(served.handle.estate_uuid);
    let sync = super::ResidentVaultSync::new(served, Arc::new(epoch_ms));
    let obsidian = super::obsidian::CommunityObsidianCoordinator::new(
        layout_dir,
        estate_id,
        Arc::new(sync),
        Arc::new(epoch_ms),
        Some(std::time::Duration::from_secs(30)),
    );
    obsidian.resume_if_enabled();
    Arc::new(obsidian)
}

/// Now in epoch milliseconds; a clock set before 1970 reads 0.
fn epoch_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX))
}
