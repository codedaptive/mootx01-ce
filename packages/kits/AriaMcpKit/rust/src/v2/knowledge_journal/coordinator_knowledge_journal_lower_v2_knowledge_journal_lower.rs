//! `impl V2KnowledgeJournalLower for CoordinatorKnowledgeJournalLower`.
//!
//! Over 150 lines: the trait impl is one impl block that cannot be split
//! without a logic edit.

use std::collections::HashSet;

use locus_kit::{kg_fact::KGFactOrigin, tunnel_operational::TunnelLifecycle};
use locus_kit::id_binding::{id_key, id_spellings};
use locus_kit::fact_query::{FactQuery, FactQueryPage, FactSourceScope};
use uuid::Uuid;

use crate::v2::read_under_grant_audit::ReadGate;
use crate::v2::write_read_under_grant::write_read_under_grant;

use super::admit_canonical_facts::admit_canonical_facts;
use super::coordinator_lower_support::{invalid_window, lock_failed, windowed_canonical_query, Failure};
use super::validate_estate::validate_estate;
use super::{
    CoordinatorKnowledgeJournalLower, V2ConnectionDirection, V2ConnectionMapRequest, V2ConnectionProposalsRequest,
    V2ConnectionSearchRequest, V2FactSearchRequest, V2FactTimelineRequest, V2FileFactRequest, V2JournalEntry,
    V2KnowledgeFact, V2KnowledgeJournalAdmission, V2KnowledgeJournalError, V2KnowledgeJournalLower,
    V2KnowledgeTunnel, V2ReadJournalRequest, V2ReviewDecision, V2RetireFactRequest, V2ReviewFactRequest,
    V2WriteJournalRequest,
};

impl V2KnowledgeJournalLower for CoordinatorKnowledgeJournalLower {
    // The admission already pairs the estate with its handle (see
    // `validate_estate`), so there is nothing to check here.
    /// After the query, a fact whose restricted or secret source fails its
    /// read-under-grant audit is left out and the query reruns without that
    /// source, so the page refills (`admit_canonical_facts`).
    fn canonical_fact_query(&self, a: &V2KnowledgeJournalAdmission, requested: &FactQuery) -> Result<FactQueryPage, Failure> {
        let mut coordinator = self.coordinator.lock().map_err(lock_failed)?;
        let drawers = coordinator.all_drawers(&a.estate_handle).map_err(Failure::failed)?;
        // Admit sources before query execution: cursors, coverage, successor
        // visibility and pagination all operate on this same allowed scope.
        let sources = drawers.into_iter().filter(|d| d.tombstoned_at.is_none()
            && d.adjective_bitmap & 63 < 32
            && d.adjective_sensitivity().raw_value() <= a.maximum_sensitivity.raw_value()
            && a.exportable(d.exportability()))
            .filter(|d| match &requested.scope {
                FactSourceScope::Estate => true,
                FactSourceScope::SourceIDs(ids) => ids.iter().any(|id| id_key(id) == id_key(&d.id)),
            }).collect::<Vec<_>>();
        let mut source_ids = sources.iter().map(|d| d.id.clone()).collect::<Vec<_>>();
        source_ids.sort(); source_ids.dedup();
        let mut query = windowed_canonical_query(requested.clone())?;
        query.scope = FactSourceScope::SourceIDs(source_ids);
        query.max_fact_sensitivity = Some(a.maximum_sensitivity.raw_value());
        query.exportable_facts_only = a.exportable_only;
        let page = coordinator.query_facts(&a.estate_handle, &query, None).map_err(Failure::failed)?;
        Ok(admit_canonical_facts(&mut coordinator, a, sources, &query, page))
    }

    fn connection_search(&self,a:&V2KnowledgeJournalAdmission,r:&V2ConnectionSearchRequest)->Result<Vec<V2KnowledgeTunnel>,Failure>{
        validate_estate(a,r.estate_id)?;
        let all=self.coordinator.lock().map_err(lock_failed)?.all_tunnels(&a.estate_handle).map_err(Failure::failed)?;
        // Endpoints match the requested memory by id_key, so an edge stored
        // in either port's spelling of the id is found.
        let key=id_key(&r.memory_id.to_string());
        let names=|endpoint:Option<&str>|endpoint.is_some_and(|x|id_key(x)==key);
        self.visible_tunnels(a,all.into_iter().filter(|t|t.lifecycle()==TunnelLifecycle::Active)
            .filter(|t|(matches!(r.direction,V2ConnectionDirection::Outgoing|V2ConnectionDirection::Both)&&names(t.source_drawer_id.as_deref()))
                ||(matches!(r.direction,V2ConnectionDirection::Incoming|V2ConnectionDirection::Both)&&names(t.target_drawer_id.as_deref())))
            .filter(|t|r.relationship.as_deref().map_or(true,|v|t.label==v)).collect(),TunnelLifecycle::Active,r.limit,&mut a.read_gate())
    }
    /// Connection map: breadth-first over settled edges, stopping at
    /// `depth` hops or once `limit` edges have been collected. The frontier
    /// holds id_key values, so an edge whose endpoint is stored in either
    /// port's spelling is followed. One read gate serves every hop, so a
    /// drawer whose audit failed stops the walk as an above-ceiling one does.
    fn connection_map(&self,a:&V2KnowledgeJournalAdmission,r:&V2ConnectionMapRequest)->Result<Vec<V2KnowledgeTunnel>,Failure>{
        validate_estate(a,r.estate_id)?;
        let mut gate=a.read_gate();
        let all=self.coordinator.lock().map_err(lock_failed)?.all_tunnels(&a.estate_handle).map_err(Failure::failed)?;
        let mut frontier=HashSet::from([id_key(&r.memory_id.to_string())]);
        let mut visited=frontier.clone();
        let mut collected=Vec::new();
        for _ in 0..r.depth {
            if frontier.is_empty() || collected.len()>=r.limit {break;}
            for t in &all {
                if t.lifecycle()!=TunnelLifecycle::Active {continue;}
                if t.source_drawer_id.as_deref().is_some_and(|x|frontier.contains(&id_key(x)))||t.target_drawer_id.as_deref().is_some_and(|x|frontier.contains(&id_key(x))) {collected.push(t.clone());}
            }
            let visible=self.visible_tunnels(a,collected.clone(),TunnelLifecycle::Active,r.limit,&mut gate)?;
            frontier=visible.into_iter().flat_map(|t|[t.from_id,t.to_id]).flatten().map(|id|id_key(&id.to_string())).filter(|id|visited.insert(id.clone())).collect();
        }
        self.visible_tunnels(a,collected,TunnelLifecycle::Active,r.limit,&mut gate)
    }
    /// Connection proposals: every untombstoned proposed edge of any kind in
    /// the estate, under the same visibility rule as the connection reads.
    fn connection_proposals(&self,a:&V2KnowledgeJournalAdmission,r:&V2ConnectionProposalsRequest)->Result<Vec<V2KnowledgeTunnel>,Failure>{
        validate_estate(a,r.estate_id)?;
        let all=self.coordinator.lock().map_err(lock_failed)?.all_tunnels(&a.estate_handle).map_err(Failure::failed)?;
        self.visible_tunnels(a,all.into_iter().filter(|t|t.tombstoned_at.is_none()).collect(),TunnelLifecycle::Proposed,r.limit,&mut a.read_gate())
    }
    /// File fact: a source memory must exist, found in any spelling of its
    /// id, and sit under the caller's ceiling, and the filed fact must
    /// project for this caller; otherwise `source_unavailable`. The fact
    /// records the source drawer's id as stored. The source's read-under-grant
    /// audit runs before the fact is written, so a failed audit refuses as an
    /// above-ceiling source does and writes nothing; the projection after the
    /// write shares its gate and never audits the source again. The second
    /// check runs after the fact is written.
    fn file_fact(&self,a:&V2KnowledgeJournalAdmission,r:&V2FileFactRequest)->Result<V2KnowledgeFact,Failure>{
        validate_estate(a,r.estate_id)?;
        let mut gate=a.read_gate();
        let mut source_stored_id=String::new();
        if let Some(source)=r.source_memory_id {
            let mut c=self.coordinator.lock().map_err(lock_failed)?;
            let e=c.estate_for(&a.estate_handle).map_err(Failure::failed)?;
            let drawer=id_spellings(&source).into_iter()
                .map(|spelling|e.drawer_by_id(&spelling))
                .find_map(|read|read.transpose())
                .transpose().map_err(Failure::failed)?
                .filter(|d|a.under_ceiling(d.adjective_sensitivity()))
                .and_then(|d|gate.admit_drawers(vec![d],|candidate|write_read_under_grant(&mut c,&a.estate_handle,candidate,a.now_millis)).pop())
                .ok_or_else(V2KnowledgeJournalError::source_unavailable)?;
            source_stored_id=drawer.id;
        }
        let c=self.coordinator.lock().map_err(lock_failed)?;
        let origin=KGFactOrigin{added_by:a.caller_binding.clone(),..KGFactOrigin::default()};
        let fact=c.add_kg_fact_with_origin(&a.estate_handle,&r.subject,&r.predicate,&r.object,&source_stored_id,&origin,r.event_time_millis.unwrap_or(a.now_millis)).map_err(Failure::failed)?;
        drop(c);
        let projected=self.project_facts(a,vec![fact],1,&mut gate)?;
        self.hydrate_canonical(a,projected)?.into_iter().next().ok_or_else(V2KnowledgeJournalError::source_unavailable)
    }
    fn fact_search(&self,a:&V2KnowledgeJournalAdmission,r:&V2FactSearchRequest)->Result<Vec<V2KnowledgeFact>,Failure>{
        validate_estate(a,r.estate_id)?;
        let facts=self.coordinator.lock().map_err(lock_failed)?.recall_kg_facts(&a.estate_handle).map_err(Failure::failed)?;
        // The call's start_date / end_date window over the
        // fact's event time, which is its filed_at.
        let window=crate::v2::event_window::window().map_err(invalid_window)?;
        let mut matching=Vec::new();
        for f in facts {
            if !window.as_ref().map_or(true,|w|w.contains(f.filed_at)) {continue;}
            // The provider's source/subject selectors are its own stable 1.1
            // contract, enforced at this boundary so a storage implementation
            // cannot broaden a first-party inventory. The public v2 grammar
            // never supplies either selector (both are None there).
            if r.source_id_exact.as_deref().is_some_and(|v|f.source_drawer_id!=v)||r.subject_exact.as_deref().is_some_and(|v|f.subject!=v) {continue;}
            let matches=r.subject.as_deref().map_or(true,|v|f.subject==v)&&r.predicate.as_deref().map_or(true,|v|f.predicate==v)&&r.object.as_deref().map_or(true,|v|f.object==v)
                &&r.query.as_deref().map_or(true,|v|{let q=v.to_lowercase();f.subject.to_lowercase().contains(&q)||f.predicate.to_lowercase().contains(&q)||f.object.to_lowercase().contains(&q)});
            if matches && r.review_state.map_or(true,|state|state.contains(&f)) {matching.push(f);}
        }
        let projected=self.project_facts(a,matching,r.limit,&mut a.read_gate())?;
        self.hydrate_canonical(a,projected)
    }
    // caller_binding is the entry point's identity (the server identity on the public
    // lane, the provider name on the first-party lane);
    // reason is forwarded from the caller's request (optional_nonempty, no length cap).
    // Retire fact: only a fact visible to this caller may be retired,
    // addressed by its stored identity; any other id is `fact_unavailable`.
    // It serves no source drawer, so its gate audits nothing.
    fn retire_fact(&self,a:&V2KnowledgeJournalAdmission,r:&V2RetireFactRequest)->Result<(),Failure>{
        validate_estate(a,r.estate_id)?;
        let facts=self.coordinator.lock().map_err(lock_failed)?.recall_kg_facts(&a.estate_handle).map_err(Failure::failed)?;
        let stored=self.visible_facts(a,facts,None,&mut ReadGate::new(a.estate_id,None,false))?.into_iter().map(|(f,_)|f.id)
            .find(|id|Uuid::parse_str(id).is_ok_and(|u|u==r.fact_id)).ok_or_else(V2KnowledgeJournalError::fact_unavailable)?;
        self.coordinator.lock().map_err(lock_failed)?.withdraw_kg_fact(&a.estate_handle,&stored,&a.caller_binding,r.reason.as_deref(),a.now_millis).map_err(Failure::failed)
    }
    /// Review fact: only a fact visible to this caller may be reviewed;
    /// accept clears its provisional state, decline retires it with the
    /// decline recorded. A fact with no review pending is `fact_not_provisional`.
    /// It serves no source drawer, so its gate audits nothing.
    fn review_fact(&self,a:&V2KnowledgeJournalAdmission,r:&V2ReviewFactRequest)->Result<(),Failure>{
        validate_estate(a,r.estate_id)?;
        let facts=self.coordinator.lock().map_err(lock_failed)?.recall_kg_facts(&a.estate_handle).map_err(Failure::failed)?;
        let stored=self.visible_facts(a,facts,None,&mut ReadGate::new(a.estate_id,None,false))?.into_iter().map(|(f,_)|f.id)
            .find(|id|Uuid::parse_str(id).is_ok_and(|u|u==r.fact_id)).ok_or_else(V2KnowledgeJournalError::fact_unavailable)?;
        let coordinator=self.coordinator.lock().map_err(lock_failed)?;
        // changed_by is the entry point's caller_binding, as for retire.
        let result=match r.decision {
            V2ReviewDecision::Accept=>coordinator.accept_kg_fact(&a.estate_handle,&stored,&a.caller_binding,a.now_millis),
            V2ReviewDecision::Decline=>coordinator.decline_kg_fact(&a.estate_handle,&stored,&a.caller_binding,r.note.as_deref(),a.now_millis),
        };
        match result {
            Ok(())=>Ok(()),
            Err(genius_locus_kit::VerbDispatchError::FactNotProvisional{..})=>Err(V2KnowledgeJournalError::fact_not_provisional()),
            Err(error)=>Err(Failure::failed(error)),
        }
    }
    fn fact_timeline(&self,a:&V2KnowledgeJournalAdmission,r:&V2FactTimelineRequest)->Result<Vec<V2KnowledgeFact>,Failure>{
        validate_estate(a,r.estate_id)?;
        let facts=self.coordinator.lock().map_err(lock_failed)?.recall_kg_fact_timeline(&a.estate_handle,Some(&r.subject)).map_err(Failure::failed)?;
        // The same event-time window fact search applies.
        let window=crate::v2::event_window::window().map_err(invalid_window)?;
        let matching=facts.into_iter().filter(|f|window.as_ref().map_or(true,|w|w.contains(f.filed_at))&&f.subject==r.subject&&r.predicate.as_deref().map_or(true,|p|f.predicate==p)).collect();
        let projected=self.project_facts(a,matching,r.limit,&mut a.read_gate())?;
        self.hydrate_canonical(a,projected)
    }
    fn write_journal(&self,a:&V2KnowledgeJournalAdmission,r:&V2WriteJournalRequest)->Result<V2JournalEntry,Failure>{
        validate_estate(a,r.estate_id)?;
        let e=self.coordinator.lock().map_err(lock_failed)?.add_diary_entry(&a.estate_handle,"mcp-agent",&r.content,r.tags.as_deref().unwrap_or("mcp-session"),"default",r.entry_time_millis.unwrap_or(a.now_millis)).map_err(Failure::failed)?;
        Ok(V2JournalEntry{agent_name:e.agent_name,entry:e.entry,written_at_millis:e.filed_at})
    }
    fn read_journal(&self,a:&V2KnowledgeJournalAdmission,r:&V2ReadJournalRequest)->Result<Vec<V2JournalEntry>,Failure>{
        validate_estate(a,r.estate_id)?;
        let entries=self.coordinator.lock().map_err(lock_failed)?.diary_entries(&a.estate_handle,"mcp-agent",r.limit).map_err(Failure::failed)?;
        Ok(entries.into_iter().filter(|e|r.before_millis.map_or(true,|v|e.filed_at<v)&&r.after_millis.map_or(true,|v|e.filed_at>v)).map(|e|V2JournalEntry{agent_name:e.agent_name,entry:e.entry,written_at_millis:e.filed_at}).collect())
    }
}
