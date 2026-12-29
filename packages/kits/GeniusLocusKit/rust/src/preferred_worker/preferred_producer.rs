// preferred_worker/preferred_producer.rs — the cross-device producer selection rule.

use super::{CoordinationPolicy, DeviceExecutionMode, DeviceExecutionPreference, FeaturePreference,
    PreferredWorkerDecision, ProviderRegistration, QualifiedWorkerProfile, WorkClaim, WorkerExecution,
    WorkerFallback, WorkerReadiness};
use crate::derivations::WorkKey;
use std::collections::{BTreeMap, BTreeSet};

fn decision(execution: WorkerExecution, selected: Option<&ProviderRegistration>,
    reason: &'static str, reconsider_at: Option<i64>) -> PreferredWorkerDecision {
    PreferredWorkerDecision { execution,
        selected_device_id: selected.map(|s| s.device_id.clone()),
        registration_id: selected.map(|s| s.id.clone()), reason, reconsider_at }
}
fn best<'a>(items: impl IntoIterator<Item=&'a ProviderRegistration>,
    ranks: &BTreeMap<String,i64>, owner: Option<&ProviderRegistration>) -> Option<&'a ProviderRegistration> {
    let mut items: Vec<_> = items.into_iter().collect();
    items.sort_by(|a,b| {
        ranks[&b.id].cmp(&ranks[&a.id])
            .then_with(|| (b.id == owner.map(|o|o.id.as_str()).unwrap_or("")).cmp(&(a.id == owner.map(|o|o.id.as_str()).unwrap_or(""))))
            .then_with(|| b.resource_class.cmp(&a.resource_class))
            .then_with(|| a.device_id.cmp(&b.device_id)).then_with(|| a.id.cmp(&b.id))
    });
    items.first().copied()
}

pub fn preferred_producer(work: &WorkKey, language: &str, shape_ids: &BTreeSet<String>, scope_ref: &str,
    local_device_id: &str, feature: &FeaturePreference, device: &DeviceExecutionPreference,
    registrations: &[ProviderRegistration], claims: &[WorkClaim], catalog: &[QualifiedWorkerProfile],
    first_owed_at: i64, now: i64, policy: &CoordinationPolicy) -> PreferredWorkerDecision {
    if !policy.is_valid() || now<0 || first_owed_at<0 || first_owed_at>now.saturating_add(policy.future_skew_millis) {
        return decision(WorkerExecution::Unavailable,None,"invalidCoordinationClockOrPolicy",None);
    }
    let quality_ranks:BTreeMap<String,i64>=registrations.iter().filter_map(|r| catalog.iter()
        .filter(|p|p.approves(r,language,shape_ids)).map(|p|p.rank).min().map(|rank|(r.id.clone(),rank))).collect();
    if feature.task_id!=work.task_id || device.task_id!=work.task_id || device.device_id!=local_device_id {
        return decision(WorkerExecution::Unavailable,None,"policyIdentityMismatch",None);
    }
    if !feature.enabled { return decision(WorkerExecution::Disabled,None,"featureDisabled",None); }
    let eligible:Vec<&ProviderRegistration> = registrations.iter().filter(|r| {
        r.task_id == work.task_id && r.contract_version > 0 && r.authorized_scope_ref == scope_ref
            && r.issued_at <= now.saturating_add(policy.future_skew_millis)
            && r.expires_at > now && now.saturating_sub(r.issued_at) <= policy.registration_max_age_millis
            && matches!(r.readiness,WorkerReadiness::Ready|WorkerReadiness::LazyReady)
            && r.language_set.iter().any(|l|l==language)
            && shape_ids.iter().all(|id|r.shape_ids.contains(id))
            && quality_ranks.contains_key(&r.id)
            && feature.desired_quality_profile.as_ref().map_or(true,|p|p==&r.quality_profile_id)
    }).collect();
    let digest = work.digest().unwrap_or_default();
    let mut live:Vec<&WorkClaim> = claims.iter().filter(|c|c.source_id==work.source_revision.source_id && c.work_key_digest==digest
        && c.issued_at <= now.saturating_add(policy.future_skew_millis) && c.expires_at>now
        && c.expires_at<=now.saturating_add(policy.claim_duration_millis).saturating_add(policy.future_skew_millis)
        && c.selection_policy_revision==policy.revision).collect();
    live.sort_by(|a,b|a.issued_at.cmp(&b.issued_at).then_with(||a.id.cmp(&b.id)));
    let claim = live.first().copied();
    let sticky=claim.or_else(||claims.iter().filter(|c|c.source_id==work.source_revision.source_id && c.work_key_digest==digest && c.issued_at<=now.saturating_add(policy.future_skew_millis)).max_by_key(|c|c.issued_at));
    let owned = sticky.and_then(|c|eligible.iter().copied().find(|r|r.id==c.registration_id && r.device_id==c.device_id));
    if let (Some(claim),Some(owned))=(claim,owned) {
        if claim.device_id==local_device_id && owned.resource_class<=device.local_budget {
            return decision(WorkerExecution::Local,Some(owned),"activeLocalClaim",Some(claim.expires_at));
        }
    }
    let local:Vec<_> = eligible.iter().copied().filter(|r|r.device_id==local_device_id
        && r.resource_class<=device.local_budget).collect();
    let selected = match device.mode {
        DeviceExecutionMode::Local => best(local.iter().copied(),&quality_ranks,owned),
        DeviceExecutionMode::DeferToPartner => best(eligible.iter().copied().filter(|r|r.device_id!=local_device_id),&quality_ranks,owned),
        DeviceExecutionMode::Auto => best(eligible.iter().copied().filter(|r|r.device_id!=local_device_id || r.resource_class<=device.local_budget),&quality_ranks,owned),
    };
    if let Some(claim)=claim { if claim.device_id!=local_device_id {
        return decision(WorkerExecution::Deferred,owned,"activeRemoteClaim",Some(claim.expires_at));
    } }
    if device.mode==DeviceExecutionMode::Local {
        return selected.map_or_else(||decision(WorkerExecution::Unavailable,None,"noQualifiedLocalProvider",None),
            |s|decision(WorkerExecution::Local,Some(s),"localOverride",None));
    }
    if let Some(selected)=selected {
        if selected.device_id==local_device_id {
            return decision(WorkerExecution::Local,Some(selected),
                if owned.map(|o|o.id.as_str())==Some(selected.id.as_str()) {"stickyOwner"}else{"qualifiedLocal"},None);
        }
        let wait_end=first_owed_at.saturating_add(device.remote_wait_millis.max(0));
        if now>=wait_end && device.fallback==WorkerFallback::LocalAfterWait {
            if let Some(fallback)=best(local.iter().copied(),&quality_ranks,owned) {
                return decision(WorkerExecution::Local,Some(fallback),"remoteWaitExpiredLocalFallback",None);
            }
        }
        return decision(WorkerExecution::Deferred,Some(selected),"preferredRemote",
            if device.fallback==WorkerFallback::LocalAfterWait {Some(wait_end)}else{None});
    }
    if device.mode==DeviceExecutionMode::DeferToPartner && (device.fallback==WorkerFallback::RemainDeferred || now<first_owed_at.saturating_add(device.remote_wait_millis.max(0))) {
        return decision(WorkerExecution::Deferred,None,"explicitDeferNoPartner",None);
    }
    best(local.iter().copied(),&quality_ranks,owned)
        .map_or_else(||decision(WorkerExecution::Unavailable,None,"noEligibleProvider",None),
            |s|decision(WorkerExecution::Local,Some(s),"mobileOnlyOrNoPartner",None))
}
