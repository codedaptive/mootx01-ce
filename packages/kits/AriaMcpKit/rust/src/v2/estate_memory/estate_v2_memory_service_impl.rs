use locus_kit::drawer::Drawer;
use locus_kit::id_binding::{id_key, texts_id_spellings};
use locus_kit::tunnel::Tunnel;
use uuid::Uuid;

use crate::estate_registry::{EstateRegistry, OpenEstate};
use crate::v2::core_memory::{V2Memory, V2MemoryFailure, V2MemoryOperationContext, V2Placement, V2TunnelRow};
use crate::v2::read_under_grant_audit::ReadGate;

use super::canonical_uuid_str::canonical_uuid_str;
use super::failure::failure;
use super::placeholder_fetch::placeholder_fetch;
use super::placement_failure::placement_failure;
use super::record_read_under_grant::record_read_under_grant;
use super::sensitivity_ceiling::sensitivity_ceiling;
use crate::v2::tunnel_kind_wire::tunnel_kind_wire;
use super::{confirmation_wire, EstateV2MemoryService};

impl<'a> EstateV2MemoryService<'a> {
    pub fn new(registry: &'a EstateRegistry, posture: crate::estate_posture::EstatePosture) -> Self {
        Self { registry, posture }
    }

    pub(super) fn estate(&self, context: &V2MemoryOperationContext) -> Result<&OpenEstate, V2MemoryFailure> {
        if context.estate_id.is_none_or(|id| id == self.registry.default.estate_id) {
            Ok(&self.registry.default)
        } else {
            Err(failure("invalid_argument", "The requested estate is not available to this caller."))
        }
    }

    pub(super) fn record(&self, estate: &OpenEstate, drawer: &Drawer, tunnels: Vec<V2TunnelRow>) -> Result<V2Memory, V2MemoryFailure> {
        let names = estate.coord.lock().map_err(|_| failure("estate_unavailable", "The estate coordinator is unavailable."))?
            .try_resolve_drawer_node_names(&estate.handle, std::slice::from_ref(&drawer.parent_node_id))
            .map_err(placement_failure)?;
        let (wing, room) = names.get(&drawer.parent_node_id).cloned().unwrap_or_default();
        let memory_id = Uuid::parse_str(&drawer.id)
            .map_err(|_| failure("invalid_estate_row", "The estate returned an invalid memory identity."))?;
        Ok(V2Memory {
            memory_id,
            subject: drawer.subject.clone(),
            // Render only at projection, after authorization, not on subject/skim reads.
            distilled: None,
            skim: None,
            content: Some(drawer.content.clone()),
            placement: Some(V2Placement { wing, room }),
            filed_at: Some(crate::result_composer::iso8601_flex(drawer.filed_at)),
            event_time: Some(crate::result_composer::iso8601_flex(drawer.event_time)),
            state: Some(format!("{:?}", drawer.state()).to_lowercase()),
            trust: Some(format!("{:?}", drawer.trust()).to_lowercase()),
            sensitivity: Some(format!("{:?}", drawer.adjective_sensitivity()).to_lowercase()),
            exportability: Some(format!("{:?}", drawer.exportability()).to_lowercase()),
            confirmation: Some(confirmation_wire::confirmation_wire(drawer.confirmation()).to_owned()),
            lineage_id: Some(drawer.lineage_id.to_string()),
            // Wrap in Some(…) so depth:full always serialises the key (even when
            // the vec is empty). project_depth() sets this to None for non-full
            // depths, causing the key to be omitted by skip_serializing_if.
            tunnels: Some(tunnels),
            fetch: placeholder_fetch(memory_id),
        })
    }

    /// Project active linked tunnels for one drawer from the request-scoped
    /// snapshot, sensitivity-filtered and capped at 50.
    ///
    /// Sensitivity gate: tunnel sensitivity <= ceiling. Far-endpoint drawers
    /// (when the far id is non-nil) are fetched and any that exceed the ceiling
    /// cause the tunnel to be dropped. The rest pass through the get's read
    /// `gate`: a restricted or secret far endpoint is audited before its id
    /// appears, and one whose audit fails, now or as a primary drawer of the
    /// same get, drops the tunnel as an above-ceiling one does.
    ///
    /// Endpoint ids are compared by `locus_kit::id_binding::id_key`, so an
    /// endpoint written in either port's spelling of `drawer_id` is linked, and
    /// each far-endpoint drawer is read in every spelling of its id.
    pub(super) fn load_tunnels(
        &self,
        estate: &OpenEstate,
        all_active: &[Tunnel],
        drawer_id: &str,
        context: &V2MemoryOperationContext,
        gate: &mut ReadGate,
    ) -> Result<Vec<V2TunnelRow>, V2MemoryFailure> {
        use locus_kit::tunnel_operational::TunnelLifecycle;

        let ceiling = sensitivity_ceiling(context);
        let drawer_key = id_key(drawer_id);
        let is_this_drawer = |endpoint: Option<&str>| endpoint.is_some_and(|id| id_key(id) == drawer_key);
        // Filter to tunnels linked to this drawer.
        let linked: Vec<_> = all_active.iter().filter(|t| {
            is_this_drawer(t.source_drawer_id.as_deref())
                || is_this_drawer(t.target_drawer_id.as_deref())
        }).collect();

        // Sensitivity gate on the tunnel itself. raw_value encodes scale-gapped
        // ordinal (0 Normal, 16 Elevated, 32 Restricted, 48 Secret) so a
        // less-than-or-equal comparison on raw_value is the correct ordering.
        let within_ceiling: Vec<_> = linked.into_iter().filter(|t| {
            t.adjective_sensitivity().raw_value() <= ceiling.raw_value()
        }).collect();

        // Cap at 50.
        let capped: Vec<_> = within_ceiling.into_iter().take(50).collect();
        if capped.is_empty() { return Ok(Vec::new()); }

        // Collect far-endpoint drawer ids for sensitivity check.
        let far_ids: Vec<&str> = capped.iter().filter_map(|t| {
            if is_this_drawer(t.source_drawer_id.as_deref()) {
                t.target_drawer_id.as_deref()
            } else {
                t.source_drawer_id.as_deref()
            }
        }).collect();

        // Fetch far-endpoint drawers in every spelling of each id. get_drawers
        // returns only those that exist; each is keyed back by id_key.
        let far_spellings = texts_id_spellings(&far_ids);
        let far_spellings: Vec<&str> = far_spellings.iter().map(String::as_str).collect();
        let endpoint_drawers = estate.coord.lock()
            .map_err(|_| failure("estate_unavailable", "The estate coordinator is unavailable."))?
            .get_drawers(&estate.handle, &far_spellings)
            .unwrap_or_default();
        let within_ceiling: Vec<Drawer> = endpoint_drawers.into_iter()
            .filter(|d| d.adjective_sensitivity().raw_value() <= ceiling.raw_value())
            .collect();
        let visible_keys: std::collections::HashSet<String> = gate
            .admit_drawers(within_ceiling, |candidate| record_read_under_grant(estate, context, candidate))
            .iter()
            .map(|d| id_key(&d.id))
            .collect();

        let rows: Vec<V2TunnelRow> = capped.iter().filter_map(|t| {
            let is_outgoing = is_this_drawer(t.source_drawer_id.as_deref());
            let far_drawer_id = if is_outgoing { t.target_drawer_id.as_deref() } else { t.source_drawer_id.as_deref() };
            // Drop the tunnel unless the far endpoint is a drawer within the
            // ceiling.
            if let Some(far_id) = far_drawer_id {
                if !visible_keys.contains(&id_key(far_id)) { return None; }
            }
            Some(V2TunnelRow {
                tunnel_id: canonical_uuid_str(&t.id),
                kind: tunnel_kind_wire(t.kind),
                lifecycle: format!("{:?}", TunnelLifecycle::Active).to_lowercase(),
                far_endpoint_id: far_drawer_id.map(canonical_uuid_str),
            })
        }).collect();

        Ok(rows)
    }
}
