use std::collections::{HashMap, HashSet};

use super::topic_basis::TopicMember;
use super::topic_live_member::TopicLiveMember;

pub(super) fn topic_basis_needs_rebuild(stored: &[TopicMember], live: &[TopicLiveMember<'_>]) -> bool {
    let by_id: HashMap<&str, &TopicLiveMember<'_>> = live.iter().map(|r| (r.id, r)).collect();
    let holds = |m: &TopicMember| by_id.get(m.id.as_str()).is_some_and(|r| r.chest_id == m.chest_id
        && m.state == Some(r.state) && m.tier == Some(r.tier)
        && r.revision.is_none_or(|v| v == m.revision) && r.digest.is_none_or(|d| d == m.digest));
    if !stored.iter().all(holds) { return true; }
    let stored_ids: HashSet<&str> = stored.iter().map(|m| m.id.as_str()).collect();
    by_id.keys().filter(|id| !stored_ids.contains(*id)).count() * 10 >= stored.len().max(1)
}
