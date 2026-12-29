//! `impl CoordinatorKnowledgeJournalLower`: the visibility filters and fact
//! projection the lower's operations share.

use std::collections::{BTreeSet, HashMap};

use locus_kit::{adjectives::State, drawer::Drawer, kg_fact::KGFact, tunnel::Tunnel, tunnel_operational::TunnelLifecycle};
use locus_kit::id_binding::text_id_spellings;
use uuid::Uuid;

use crate::v2::read_under_grant_audit::ReadGate;
use crate::v2::write_read_under_grant::write_read_under_grant;

use super::coordinator_lower_support::{lock_failed, Failure};
use super::drawer_in_any_spelling::drawer_in_any_spelling;
use super::state_name::state_name;
use crate::v2::tunnel_kind_wire::tunnel_kind_wire;
use super::{CoordinatorKnowledgeJournalLower, V2KnowledgeFact, V2KnowledgeJournalAdmission, V2KnowledgeJournalError, V2KnowledgeTunnel};

impl CoordinatorKnowledgeJournalLower {
    /// Visible tunnels: one row per tunnel id, in id order; a tunnel
    /// is kept when its lifecycle is `lifecycle` (the connection reads pass
    /// `Active`, the proposals read `Proposed`), it is under the ceiling, its
    /// ids are UUIDs, and every endpoint it names resolves to a drawer under
    /// the ceiling, read in any spelling of its id, and passes `gate`. A
    /// tunnel whose endpoint is missing is dropped, never an error; one whose
    /// endpoint's read-under-grant audit fails is dropped as an above-ceiling
    /// one is. The limit applies after the filter, and endpoints are audited
    /// only for tunnels taken before it.
    pub(super) fn visible_tunnels(&self,a:&V2KnowledgeJournalAdmission,tunnels:Vec<Tunnel>,lifecycle:TunnelLifecycle,limit:usize,gate:&mut ReadGate)->Result<Vec<V2KnowledgeTunnel>,Failure> {
        let mut unique:std::collections::BTreeMap<String,Tunnel>=std::collections::BTreeMap::new();
        for t in tunnels {unique.entry(t.id.clone()).or_insert(t);}
        let mut c=self.coordinator.lock().map_err(lock_failed)?;
        c.estate_for(&a.estate_handle).map_err(Failure::failed)?;
        let mut rows=Vec::new();
        for t in unique.into_values() {
            if rows.len()==limit {break;}
            if t.lifecycle()!=lifecycle || !a.under_ceiling(t.adjective_sensitivity()) {continue;}
            let Ok(tunnel_id)=Uuid::parse_str(&t.id) else {continue};
            let from=t.source_drawer_id.as_deref().map(Uuid::parse_str).transpose();
            let to=t.target_drawer_id.as_deref().map(Uuid::parse_str).transpose();
            let (Ok(from_id),Ok(to_id))=(from,to) else {continue};
            let estate=c.estate_for(&a.estate_handle).map_err(Failure::failed)?;
            let mut endpoints=Vec::new();
            for id in [t.source_drawer_id.as_deref(),t.target_drawer_id.as_deref()].into_iter().flatten() {
                endpoints.push(drawer_in_any_spelling(estate,id).map_err(Failure::failed)?.filter(|d|a.under_ceiling(d.adjective_sensitivity())));
            }
            let Some(endpoints)=endpoints.into_iter().collect::<Option<Vec<Drawer>>>() else {continue};
            let visible=endpoints.into_iter().all(|d|!gate.admit_drawers(vec![d],|candidate|write_read_under_grant(&mut c,&a.estate_handle,candidate,a.now_millis)).is_empty());
            if !visible {continue;}
            rows.push(V2KnowledgeTunnel{tunnel_id,from_id,to_id,kind:tunnel_kind_wire(t.kind),lifecycle:format!("{:?}",t.lifecycle()).to_lowercase()});
        }
        Ok(rows)
    }
    /// Attaches each fact's stored canonical value, looked up by the fact id
    /// exactly as it is stored (the Swift port writes uppercase UUIDs; Rust
    /// writes lowercase). Only that spelling is read, so a canonical row filed
    /// under another spelling of the same UUID never attaches to the fact.
    pub(super) fn hydrate_canonical(&self,a:&V2KnowledgeJournalAdmission,facts:Vec<(String,V2KnowledgeFact)>)->Result<Vec<V2KnowledgeFact>,Failure> {
        let c=self.coordinator.lock().map_err(lock_failed)?;
        let ids=facts.iter().map(|(id,_)|id.clone()).collect::<Vec<_>>();
        let mut values=c.canonical_fact_values(&a.estate_handle,&ids).map_err(Failure::failed)?;
        Ok(facts.into_iter().map(|(id,mut fact)|{fact.canonical_value=values.remove(&id);fact}).collect())
    }
    /// Visible facts: facts under the fact gate whose source, when
    /// they have one, is present and passes `source_visible`. A missing or
    /// hidden source hides the fact, and so does a source that does not pass
    /// `gate` (its read-under-grant audit failed). Each survivor carries its
    /// visible source. Stops after `limit` survivors, so no source after the
    /// limit is audited.
    pub(super) fn visible_facts(&self,a:&V2KnowledgeJournalAdmission,facts:Vec<KGFact>,limit:Option<usize>,gate:&mut ReadGate)->Result<Vec<(KGFact,Option<Drawer>)>,Failure> {
        let mut c=self.coordinator.lock().map_err(lock_failed)?;
        c.estate_for(&a.estate_handle).map_err(Failure::failed)?;
        let mut sources:HashMap<String,Option<Drawer>>=HashMap::new();
        let mut out=Vec::new();
        for f in facts.into_iter().filter(|f|a.fact_admitted(f)) {
            if limit.is_some_and(|n|out.len()>=n) {break;}
            if f.source_drawer_id.is_empty() {out.push((f,None));continue;}
            if !sources.contains_key(&f.source_drawer_id) {
                let estate=c.estate_for(&a.estate_handle).map_err(Failure::failed)?;
                let source=drawer_in_any_spelling(estate,&f.source_drawer_id).map_err(Failure::failed)?.filter(|d|a.source_visible(d))
                    .and_then(|d|gate.admit_drawers(vec![d],|candidate|write_read_under_grant(&mut c,&a.estate_handle,candidate,a.now_millis)).pop());
                sources.insert(f.source_drawer_id.clone(),source);
            }
            if let Some(source)=sources[&f.source_drawer_id].clone() {out.push((f,Some(source)));}
        }
        Ok(out)
    }

    /// The visible facts, then each superseded
    /// source's successors resolved once. Successor edges come from GLK
    /// `active_tunnels_to` and are gated, and so are their source drawers,
    /// so a hidden successor never leaks through a visible predecessor. The
    /// read's one `gate` serves the sources and the successor drawers alike.
    /// Projects visible facts, each paired with its stored id string (the key
    /// of its canonical row; `hydrate_canonical`).
    pub(super) fn project_facts(&self,a:&V2KnowledgeJournalAdmission,facts:Vec<KGFact>,limit:usize,gate:&mut ReadGate)->Result<Vec<(String,V2KnowledgeFact)>,Failure> {
        let selected=self.visible_facts(a,facts,Some(limit),gate)?;
        let superseded:BTreeSet<String>=selected.iter().filter_map(|(_,source)|source.as_ref())
            .filter(|d|d.state()==State::Superseded).map(|d|d.id.clone()).collect();
        let mut successors:HashMap<String,Vec<Uuid>>=HashMap::new();
        if !superseded.is_empty() {
            let mut c=self.coordinator.lock().map_err(lock_failed)?;
            c.estate_for(&a.estate_handle).map_err(Failure::failed)?;
            for source_id in superseded {
                // The lower target query matches stored text exactly; widen
                // every leg before applying the unchanged edge and drawer gates.
                let mut from=BTreeSet::new();
                for spelling in text_id_spellings(&source_id) {
                    from.extend(c.active_tunnels_to(&a.estate_handle,&spelling).map_err(Failure::failed)?
                        .into_iter().filter(|t|a.successor_edge_admitted(t)).filter_map(|t|t.source_drawer_id));
                }
                let mut ids=Vec::new();
                for id in from {
                    let estate=c.estate_for(&a.estate_handle).map_err(Failure::failed)?;
                    let successor=drawer_in_any_spelling(estate,&id).map_err(Failure::failed)?.filter(|d|a.source_visible(d))
                        .and_then(|d|gate.admit_drawers(vec![d],|candidate|write_read_under_grant(&mut c,&a.estate_handle,candidate,a.now_millis)).pop());
                    if let Some(d)=successor {
                        if let Ok(uuid)=Uuid::parse_str(&d.id) {ids.push(uuid);}
                    }
                }
                // Uuid orders by bytes, which is the order of its hex spelling.
                ids.sort();
                ids.dedup();
                successors.insert(source_id,ids);
            }
        }
        selected.into_iter().map(|(f,source)|{
            let fact_id=Uuid::parse_str(&f.id).map_err(|_|V2KnowledgeJournalError::non_uuid_fact_id())?;
            let state=state_name(f.state()).to_owned();
            let source_memory_id=Uuid::parse_str(&f.source_drawer_id).ok();
            let evidence_quote=(!f.evidence_quote.is_empty()).then(||f.evidence_quote.clone());
            let provisional=f.is_provisional();
            let stored_id=f.id.clone();
            Ok((stored_id,V2KnowledgeFact{canonical_value:None,fact_id,subject:f.subject,predicate:f.predicate,object:f.object,source_memory_id,event_time_millis:f.filed_at,state,
                source_state:source.as_ref().map(|d|state_name(d.state()).to_owned()),
                source_filed_at_millis:source.as_ref().map(|d|d.filed_at),
                source_event_time_millis:source.as_ref().map(|d|d.event_time),
                source_superseded_by:source.as_ref().map(|d|successors.get(&d.id).cloned().unwrap_or_default()),
                evidence_quote,provisional}))
        }).collect()
    }
}
