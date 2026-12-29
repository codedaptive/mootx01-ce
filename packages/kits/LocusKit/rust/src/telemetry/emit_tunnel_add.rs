use intellectus_lib::{StatSample, report};
use uuid::Uuid;

/// Emit a tunnel-add metric for raw or audited insertion, or a committed proposal batch.
///
/// Called after insertion in `DrawerStoreCore::add_tunnel`, after the transaction
/// commits in `DrawerStoreCore::add_tunnel_audited`, and once per `Created` after
/// `DrawerStoreCore::atomic_file_conflict_proposals` commits.
/// `now_secs` is the stored `filed_at` or the batch's `now`, converted from epoch milliseconds.
///
/// Emits one metric:
/// - `locuskit.tunnel.add_count`: 1.0 per successful insertion or committed batch creation.
///
/// Tags: `estate`. Tracks link density growth between drawers.
#[inline(always)]
pub(crate) fn emit_tunnel_add(now_secs: f64, estate: &Uuid) {
    let estate_tag = estate.to_string();
    report!({
        let mut tags = std::collections::HashMap::new();
        tags.insert("estate".to_string(), estate_tag.clone());
        StatSample::metric(
            "locuskit.tunnel.add_count".to_string(),
            1.0,
            tags,
            now_secs,
        )
    });
}
