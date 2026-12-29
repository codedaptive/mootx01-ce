// preferred_worker/provider_upgrade_target.rs — the better-ranked profile an accepted result may
// be upgraded to.

use super::{FeaturePreference, QualifiedWorkerProfile};
use std::collections::BTreeSet;

pub fn provider_upgrade_target(accepted:&crate::derivations::DerivationResult,
    config:&crate::preferred_worker_control::PreferredWorkerConfiguration,feature:&FeaturePreference)->Option<QualifiedWorkerProfile> {
    let shapes:BTreeSet<_>=accepted.coverage.requested_shape_ids.iter().cloned().collect();
    let matching:Vec<_>=config.catalog.iter().filter(|p|p.task_id==accepted.work_key.task_id && p.language==config.language
        && p.contract_version>0 && !p.quality_profile_id.is_empty() && shapes.is_subset(&p.shape_ids)).collect();
    let old_rank=matching.iter().filter(|p|p.package_id==accepted.package_id && p.provider_recipe_id==accepted.provider_recipe_id
        && p.quality_profile_id==accepted.quality_profile_id).map(|p|p.rank).max()?;
    let mut targets:Vec<_>=matching.into_iter().filter(|p|p.rank>old_rank && feature.desired_quality_profile.as_ref()
        .map_or(true,|q|q==&p.quality_profile_id)).cloned().collect();
    targets.sort_by(|a,b|b.rank.cmp(&a.rank).then_with(||(&a.quality_profile_id,&a.package_id,&a.provider_recipe_id,a.contract_version.to_string())
        .cmp(&(&b.quality_profile_id,&b.package_id,&b.provider_recipe_id,b.contract_version.to_string()))));
    targets.into_iter().next()
}
