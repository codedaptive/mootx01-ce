// The fixture's lookups and builders: drawer keys to ids and back, rows,
// units, tunnels and lineages, plus the tunnel-kind and state decoders.

use genius_locus_kit::composed_recall_operators::{ComposedRow, ComposedUnit};
use locus_kit::adjectives::State;
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelKind;

use super::support::{DrawerSpec, EdgeSpec, Fixture};

impl Fixture {
    pub(super) fn drawer(&self, key: &str) -> &DrawerSpec {
        self.drawers.iter().find(|d| d.key == key).unwrap_or_else(|| panic!("no drawer {key}"))
    }
    /// The drawer id a key names, or the key itself for an end outside the fixture.
    pub(super) fn id(&self, key: &str) -> String {
        self.drawers.iter().find(|d| d.key == key).map(|d| d.id.clone()).unwrap_or_else(|| key.to_string())
    }
    pub(super) fn key(&self, id: &str) -> String {
        self.drawers
            .iter()
            .find(|d| d.id.eq_ignore_ascii_case(id))
            .map(|d| d.key.clone())
            .unwrap_or_else(|| id.to_string())
    }
    pub(super) fn time(&self, offset: i64) -> i64 {
        self.base_time + offset
    }
    fn row(&self, key: &str) -> ComposedRow {
        let d = self.drawer(key);
        ComposedRow { id: d.id.clone(), event_time: self.time(d.offset), wing: d.wing.clone(), room: d.room.clone() }
    }
    pub(super) fn rows(&self, keys: &[String]) -> Vec<ComposedRow> {
        keys.iter().map(|k| self.row(k)).collect()
    }
    pub(super) fn unit(&self, keys: &[String]) -> ComposedUnit {
        ComposedUnit::new(self.rows(keys))
    }
    pub(super) fn keys(&self, units: &[ComposedUnit]) -> Vec<Vec<String>> {
        units.iter().map(|u| u.members.iter().map(|m| self.key(&m.id)).collect()).collect()
    }
    /// An operator case's tunnels (ids `edge-0`, `edge-1`, ...).
    pub(super) fn tunnels(&self, edges: &[EdgeSpec]) -> Vec<Tunnel> {
        edges
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let mut t = Tunnel::new(
                    format!("edge-{i}"),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    "composed-fixture".to_string(),
                    self.time(0) * 1000,
                );
                t.kind = kind(&e.kind);
                t.source_drawer_id = Some(self.id(&e.source));
                t.target_drawer_id = Some(self.id(&e.target));
                t
            })
            .collect()
    }
    /// The fixture's lineage for a drawer: its own id, or the id of the
    /// drawer its lineage continues.
    pub(super) fn lineage(&self, key: &str) -> String {
        self.id(self.drawer(key).lineage_of.as_deref().unwrap_or(key)).to_lowercase()
    }
}

fn kind(name: &str) -> TunnelKind {
    match name {
        "parent" => TunnelKind::Parent,
        "respondsTo" => TunnelKind::RespondsTo,
        "supersedes" => TunnelKind::Supersedes,
        "references" => TunnelKind::References,
        other => panic!("unknown tunnel kind {other}"),
    }
}

pub(super) fn state_raw(state: &str) -> i64 {
    match state {
        "active" => State::Active.raw_value(),
        "superseded" => State::Superseded.raw_value(),
        other => panic!("unknown state {other}"),
    }
}
